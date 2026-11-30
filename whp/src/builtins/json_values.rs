// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! PHP's values as the trees `crate::json` writes and reads: a value made a tree for
//! `json_encode`, objects among it, and a tree `json_decode` read made PHP's values, its objects
//! `stdClass`es made in PHP's order.

use std::collections::HashMap;

use super::*;

/// What an encoding's walk is inside: the arrays, the objects written by their properties, and
/// the `JsonSerializable` objects whose answers are being written. An object met again inside
/// itself the same way is the recursion; a `JsonSerializable` one whose `jsonSerialize()` gave
/// back the object itself is written by its properties, no longer as one being answered for.
#[derive(Clone, Default)]
struct Inside {
    arrays: HashSet<ArrayRef>,
    objects: HashSet<ObjRef>,
    serializing: HashSet<ObjRef>,
}

/// An object whose `jsonSerialize()` gives its part of a tree, by the tree's number for it, with
/// what the walk was inside where it met it.
pub(super) struct Part {
    obj: ObjRef,
    inside: Inside,
}

/// An array or an object being made into a tree: what it holds still to make, the key or name of
/// the entry being made, and the entries made.
enum Building {
    Array {
        a: ArrayRef,
        entries: std::vec::IntoIter<(Key, Value)>,
        key: Option<json::Key>,
        made: Vec<(json::Key, Tree)>,
    },
    Object {
        o: ObjRef,
        props: std::vec::IntoIter<(Vec<u8>, Value)>,
        name: Option<Vec<u8>>,
        made: Vec<(Vec<u8>, Tree)>,
    },
}

/// What `json_encode` of an object of a plugin's class meets, whose state PHP's encoding cannot
/// read.
const PLUGIN_OBJECT: &str = "json_encode() of an object of a plugin's class";

/// The public properties of object `o`, set, in order, by name.
fn public_props(b: &Blocks, o: ObjRef) -> Vec<(Vec<u8>, Value)> {
    b.object_props(o)
        .into_iter()
        .filter_map(|(k, s)| {
            let name = match k {
                Key::Int(i) => i.to_string().into_bytes(),
                Key::Str(s) => b.bytes(s).to_vec(),
            };
            (name.first() != Some(&0)).then(|| (name, b.deref(s)))
        })
        .collect()
}

/// The tree an object stands for, or the object to walk into: a backed enum's case is its value,
/// a case of an enum with no values one JSON has no form for, a `JsonSerializable` object a part
/// its `jsonSerialize()` gives (unless `plain`), an object met inside itself the recursion.
fn object_tree(
    b: &Blocks,
    o: ObjRef,
    inside: &Inside,
    plain: bool,
    parts: &mut Vec<Part>,
    line: u32,
) -> Result<Option<Tree>, Refusal> {
    let class = b.class_of(o);
    let serializable = class
        .kin
        .interfaces
        .iter()
        .any(|(k, _)| **k == *b"jsonserializable");
    // An enum that is `JsonSerializable` is written as its `jsonSerialize()` gives.
    if class.kin.kind == ClassKind::Enum && (plain || !serializable) {
        if class.kin.backing.is_none() {
            return Ok(Some(Tree::NonBackedEnum));
        }
        let value = public_props(b, o)
            .into_iter()
            .find(|(n, _)| n == b"value")
            .map(|(_, v)| v);
        return Ok(Some(match value {
            Some(Value::Int(i)) => Tree::Int(i),
            Some(Value::Str(s)) => Tree::Bytes(b.bytes(s).to_vec()),
            _ => unreachable!("a backed case's value"),
        }));
    }
    // One whose class answers for its members has no property a page reads, as PHP encodes it.
    if b.has_state(o) && !crate::plugin::is_base(class) && !class.kin.answers {
        return Err(Refusal::at(PLUGIN_OBJECT, line));
    }
    if !plain && serializable {
        if inside.serializing.contains(&o) {
            return Ok(Some(Tree::Recursion));
        }
        parts.push(Part {
            obj: o,
            inside: inside.clone(),
        });
        return Ok(Some(Tree::Opaque(parts.len() - 1)));
    }
    if inside.objects.contains(&o) {
        return Ok(Some(Tree::Recursion));
    }
    Ok(None)
}

/// A value as the tree `json_encode` writes, the walk already `inside`; where `plain`, an object
/// written by its properties even where it is `JsonSerializable`. The arrays and objects being
/// made are kept on a list of the walk's own, never on the thread's stack. An array met inside
/// itself is refused.
fn json_tree(
    b: &Blocks,
    v: Value,
    mut inside: Inside,
    mut plain: bool,
    parts: &mut Vec<Part>,
    line: u32,
) -> Result<Tree, Refusal> {
    let mut walk: Vec<Building> = Vec::new();
    let mut next = Some(v);
    loop {
        let first_plain = std::mem::take(&mut plain);
        let mut made = match next.take() {
            Some(Value::Array(a)) => {
                enter(a, &mut inside.arrays, "encoded by json_encode()", line)?;
                let entries = b.entries(a);
                walk.push(Building::Array {
                    a,
                    made: Vec::with_capacity(entries.len()),
                    entries: entries.into_iter(),
                    key: None,
                });
                None
            }
            Some(Value::Object(o)) => match object_tree(b, o, &inside, first_plain, parts, line)? {
                Some(t) => Some(t),
                None => {
                    inside.objects.insert(o);
                    let props = public_props(b, o);
                    walk.push(Building::Object {
                        o,
                        made: Vec::with_capacity(props.len()),
                        props: props.into_iter(),
                        name: None,
                    });
                    None
                }
            },
            Some(Value::Null) | None => Some(Tree::Null),
            Some(Value::Bool(x)) => Some(Tree::Bool(x)),
            Some(Value::Int(i)) => Some(Tree::Int(i)),
            Some(Value::Float(x)) => Some(Tree::Float(x)),
            Some(Value::Str(s)) => Some(Tree::Bytes(b.bytes(s).to_vec())),
        };
        loop {
            let Some(top) = walk.last_mut() else {
                return Ok(made.expect("a value made"));
            };
            let step = match top {
                Building::Array {
                    entries,
                    key,
                    made: done,
                    ..
                } => {
                    if let Some(t) = made.take() {
                        done.push((key.take().expect("the key of the entry made"), t));
                    }
                    entries.next().map(|(k, e)| {
                        *key = Some(match k {
                            Key::Int(i) => json::Key::Int(i),
                            Key::Str(s) => json::Key::Bytes(b.bytes(s).to_vec()),
                        });
                        e
                    })
                }
                Building::Object {
                    props,
                    name,
                    made: done,
                    ..
                } => {
                    if let Some(t) = made.take() {
                        done.push((name.take().expect("the name of the property made"), t));
                    }
                    props.next().map(|(n, e)| {
                        *name = Some(n);
                        e
                    })
                }
            };
            match step {
                Some(e) => {
                    next = Some(e);
                    break;
                }
                None => match walk.pop().expect("an array or object being made") {
                    Building::Array { a, made: done, .. } => {
                        inside.arrays.remove(&a);
                        made = Some(Tree::array(done));
                    }
                    Building::Object { o, made: done, .. } => {
                        inside.objects.remove(&o);
                        made = Some(Tree::Object(done));
                    }
                },
            }
        }
    }
}

/// Why an encoding stopped before its end: it needs the `jsonSerialize()` of the part by this
/// number called, or what a part gave is refused.
enum Stop {
    Needs(usize),
    Refused(Refusal),
}

/// What `json_encode` is handed for the parts of its tree each `JsonSerializable` object gives:
/// the answers of the `jsonSerialize()` calls made, by their parts' numbers, each made a tree
/// when the encoding reaches it.
struct Given<'a> {
    b: &'a Blocks,
    parts: Vec<Part>,
    given: &'a HashMap<usize, Value>,
    /// Where kept, each tree a part's answer was made, in the order the encoding reached them.
    trail: Option<&'a mut Vec<Tree>>,
    line: u32,
}

impl json::encode::Supply for Given<'_> {
    type Stop = Stop;

    fn expand(&mut self, id: usize) -> Result<Tree, Stop> {
        let Some(&v) = self.given.get(&id) else {
            return Err(Stop::Needs(id));
        };
        let part = &self.parts[id];
        let obj = part.obj;
        let mut inside = part.inside.clone();
        // An object that answers with itself is written by its properties.
        let plain = matches!(v, Value::Object(o) if o == obj);
        if !plain {
            inside.serializing.insert(obj);
        }
        let t = json_tree(self.b, v, inside, plain, &mut self.parts, self.line)
            .map_err(Stop::Refused)?;
        if let Some(trail) = self.trail.as_deref_mut() {
            trail.push(t.clone());
        }
        Ok(t)
    }
}

/// How far `json_encode` of a value gets: to its end, or to a part whose `jsonSerialize()` is
/// not yet called, with that part's number and its object; or, where only that was asked, to a
/// tree with no such part.
pub(super) enum Encoding {
    Done(json::encode::Encoded),
    Needs(usize, ObjRef),
    NoParts,
}

/// `json_encode` of `v` under `flags` and `depth`, the `jsonSerialize()` calls made so far
/// `given`. Where `trail` is kept, the encoding is walked only to learn what it needs next: a
/// tree with no part is not encoded, and each tree made is kept there, the value's first. Floats
/// are written at the request's `serialize_precision`.
pub(super) fn encoding(
    b: &Blocks,
    v: Value,
    flags: i64,
    depth: i64,
    given: &HashMap<usize, Value>,
    mut trail: Option<&mut Vec<Tree>>,
    line: u32,
) -> Result<Encoding, Refusal> {
    let mut parts = Vec::new();
    let tree = json_tree(b, v, Inside::default(), false, &mut parts, line)?;
    if let Some(t) = trail.as_deref_mut() {
        if parts.is_empty() {
            return Ok(Encoding::NoParts);
        }
        t.push(tree.clone());
    }
    let precision = b.serialize_precision;
    let room = b.string_room();
    let mut supply = Given {
        b,
        parts,
        given,
        trail,
        line,
    };
    let ceiling = room.saturating_add(1);
    match json::encode::encode_at(tree, flags, depth, &mut supply, ceiling, precision) {
        Ok(e) => Ok(Encoding::Done(e)),
        Err(json::encode::Failed::TooLong(n)) => Err(Refusal::at(
            format!(
                "json_encode() of a text of {n} bytes or more, past the {room} bytes the \
                 request's memory_limit leaves a string"
            ),
            line,
        )),
        Err(json::encode::Failed::Stopped(Stop::Needs(id))) => {
            Ok(Encoding::Needs(id, supply.parts[id].obj))
        }
        Err(json::encode::Failed::Stopped(Stop::Refused(r))) => Err(r),
    }
}

// ---------------------------------------------------------------------------------------------
// json_decode

/// An array or an object being made of a tree: what it holds still to make, the key or name of
/// the entry being made. An object is made once its first property's value is, or at its end
/// where it has none, as PHP's parser makes it.
enum Making {
    List(ArrayRef, std::vec::IntoIter<Tree>),
    Map(ArrayRef, std::vec::IntoIter<(json::Key, Tree)>, Option<Key>),
    Object(
        Option<ObjRef>,
        std::vec::IntoIter<(Vec<u8>, Tree)>,
        Option<Vec<u8>>,
    ),
}

/// The tree's children, taken out of it.
fn taken(t: &mut Tree) -> Tree {
    std::mem::take(t)
}

/// The value a tree `json_decode` read stands for, made in the innermost block. The arrays and
/// objects being made are kept on a list of the walk's own, never on the thread's stack.
fn tree_value(b: &mut Blocks, tree: Tree, line: u32) -> Result<Value, Refusal> {
    let d = b.current_block();
    let mut walk: Vec<Making> = Vec::new();
    let mut next = Some(tree);
    loop {
        let mut made = match next.take() {
            None => unreachable!("a tree to make"),
            Some(mut t) => match &mut t {
                Tree::Null => Some(Value::Null),
                Tree::Bool(x) => Some(Value::Bool(*x)),
                Tree::Int(i) => Some(Value::Int(*i)),
                Tree::Float(x) => Some(Value::Float(*x)),
                Tree::Bytes(s) => Some(Value::Str(b.adopt(d, std::mem::take(s)))),
                Tree::List(items) => {
                    walk.push(Making::List(
                        b.new_array(d),
                        std::mem::take(items).into_iter(),
                    ));
                    None
                }
                Tree::Map(entries) => {
                    let entries = std::mem::take(entries).into_iter();
                    walk.push(Making::Map(b.new_array(d), entries, None));
                    None
                }
                Tree::Object(members) => {
                    walk.push(Making::Object(
                        None,
                        std::mem::take(members).into_iter(),
                        None,
                    ));
                    None
                }
                _ => unreachable!("a tree json_decode reads"),
            },
        };
        loop {
            let Some(top) = walk.last_mut() else {
                return Ok(made.expect("a value made"));
            };
            if let Some(v) = made.take() {
                match top {
                    Making::List(a, _) => {
                        b.push(*a, v, line)?;
                    }
                    Making::Map(a, _, key) => {
                        b.set(*a, key.take().expect("the key of the entry made"), v, line)?;
                    }
                    Making::Object(o, _, name) => {
                        let o = *o.get_or_insert_with(|| {
                            b.new_object(&crate::compile::STD_CLASS, Vec::new(), d)
                        });
                        let name = name.take().expect("the name of the property made");
                        let name = b.adopt(d, name);
                        b.write(At::Prop(o, name), v, line)?;
                    }
                }
            }
            let step = match top {
                Making::List(_, items) => items.next(),
                Making::Map(_, entries, key) => entries.next().map(|(k, mut t)| {
                    *key = Some(match k {
                        json::Key::Int(i) => Key::Int(i),
                        json::Key::Bytes(s) => Key::Str(b.adopt(d, s)),
                    });
                    taken(&mut t)
                }),
                Making::Object(_, members, name) => members.next().map(|(n, mut t)| {
                    *name = Some(n);
                    taken(&mut t)
                }),
            };
            match step {
                Some(t) => {
                    next = Some(t);
                    break;
                }
                None => {
                    made = Some(match walk.pop().expect("an array or object being made") {
                        Making::List(a, _) | Making::Map(a, ..) => Value::Array(a),
                        Making::Object(Some(o), ..) => Value::Object(o),
                        Making::Object(None, ..) => {
                            Value::Object(b.new_object(&crate::compile::STD_CLASS, Vec::new(), d))
                        }
                    });
                }
            }
        }
    }
}

/// What a JSON function's answer `JSON_THROW_ON_ERROR` asked thrown meets.
fn json_thrown(err: json::Error, line: u32) -> Refusal {
    Refusal::throws(b"JsonException", err.message(), line).with_code(err.code())
}

/// `json_decode($json, $associative, $depth, $flags)`.
pub(super) fn json_decode(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let text = string_arg(b, args[0], line)?.into_owned();
    let associative = match args.get(1) {
        None | Some(Value::Null) => None,
        Some(&v) => Some(bool_arg(b, v, "json_decode", line)?),
    };
    let depth = match args.get(2) {
        None => json::DEFAULT_DEPTH,
        Some(&v) => int_arg(b, v, line)?,
    };
    let flags = match args.get(3) {
        None => 0,
        Some(&v) => int_arg(b, v, line)?,
    };
    if let Err(m) = json::decode_args(depth) {
        return Err(Refusal::throws(VALUE_ERROR, m, line));
    }
    let arrays = json::as_arrays(associative, flags);
    let o = json::decoded(flags, json::decode::decode(&text, arrays, depth, flags));
    if let Some(last) = o.last {
        b.set_json_error(last);
    }
    match o.answer {
        json::Answer::Value(t) => tree_value(b, t, line),
        json::Answer::Throw(err) => Err(json_thrown(err, line)),
    }
}

/// `json_validate($json, $depth, $flags)`.
pub(super) fn json_validate(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let text = string_arg(b, args[0], line)?.into_owned();
    let depth = match args.get(1) {
        None => json::DEFAULT_DEPTH,
        Some(&v) => int_arg(b, v, line)?,
    };
    let flags = match args.get(2) {
        None => 0,
        Some(&v) => int_arg(b, v, line)?,
    };
    if let Err(m) = json::validate_args(depth, flags) {
        return Err(Refusal::throws(VALUE_ERROR, m, line));
    }
    let o = json::validated(json::decode::validate(&text, depth, flags));
    if let Some(last) = o.last {
        b.set_json_error(last);
    }
    match o.answer {
        json::Answer::Value(ok) => Ok(Value::Bool(ok)),
        json::Answer::Throw(err) => Err(json_thrown(err, line)),
    }
}
