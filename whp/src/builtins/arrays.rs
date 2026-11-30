// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! PHP's array functions that take no callback: keys and their case, chunks, columns, the
//! differences and intersections, merges and replacements, padding, the product, the unique
//! values, and `range`. Each gives back a new array, a copy of the one it was given (its next key
//! and its pointer with it), or that array itself, as PHP does in each case; an element held by
//! reference elsewhere stays that reference in it, as a copy keeps it.

use std::collections::HashMap;

use super::*;
use crate::value::{UNCALLED_TO_STRING, int_key};

// ---------------------------------------------------------------------------------------------
// Making arrays

/// A key as a map of the made array holds it, apart from the blocks.
#[derive(Hash, PartialEq, Eq, Clone)]
enum Owned {
    Int(i64),
    Str(Vec<u8>),
}

fn owned(b: &Blocks, k: Key) -> Owned {
    match k {
        Key::Int(i) => Owned::Int(i),
        Key::Str(s) => Owned::Str(b.bytes(s).to_vec()),
    }
}

/// An element of an array being made: one taken from another array's slot, as a copy takes it;
/// a value held elsewhere, which the array holds too; or a value that needs no holder, a scalar.
enum Item {
    Slot(Slot),
    Plain(Value),
    Made(Value),
}

/// An array being made, its elements in order, each key once.
#[derive(Default)]
struct Making {
    items: Vec<(Key, Item)>,
    at: HashMap<Owned, usize>,
    /// The int key after the greatest it holds, which an element appended takes; none where it
    /// holds no int key, and 0 is taken.
    next: Option<i64>,
    /// It holds the greatest int key, so that an element appended has none to take.
    full: bool,
}

impl Making {
    fn get_mut(&mut self, b: &Blocks, k: Key) -> Option<&mut Item> {
        let i = *self.at.get(&owned(b, k))?;
        Some(&mut self.items[i].1)
    }

    /// Sets `k` to `item`: in its place where the key is there already, or at the end.
    fn put(&mut self, b: &Blocks, k: Key, item: Item) {
        if let Key::Int(i) = k {
            self.full |= i == i64::MAX;
            let after = i.saturating_add(1);
            self.next = Some(self.next.map_or(after, |n| n.max(after)));
        }
        match self.at.get(&owned(b, k)) {
            Some(&i) => self.items[i].1 = item,
            None => {
                self.at.insert(owned(b, k), self.items.len());
                self.items.push((k, item));
            }
        }
    }

    /// Appends `item` under the next int key: refused where there is none.
    fn push(&mut self, b: &Blocks, item: Item, line: u32) -> Result<(), Refusal> {
        if self.full {
            return Err(crate::block::full_array(line));
        }
        let k = Key::Int(self.next.unwrap_or(0));
        self.put(b, k, item);
        Ok(())
    }

    fn len(&self) -> usize {
        self.items.len()
    }
}

/// The array made of `m`, in the request's innermost block.
fn build(b: &mut Blocks, m: Making, line: u32) -> Result<ArrayRef, Refusal> {
    b.array_fits(m.len() as u64, line)?;
    let new = b.new_array(b.current_block());
    for (k, item) in m.items {
        place(b, new, k, item, line)?;
    }
    Ok(new)
}

/// Puts `item` in array `new` under `k`.
fn place(b: &mut Blocks, new: ArrayRef, k: Key, item: Item, line: u32) -> Result<(), Refusal> {
    let s = match item {
        Item::Slot(s) => taken_slot(b, s),
        Item::Plain(v) => {
            b.share(v);
            Slot::Val(v)
        }
        Item::Made(v) => Slot::Val(v),
    };
    b.replace(new, k, s, line)
}

/// The slot an element takes for slot `s` of another array, as a copy takes it: a reference held
/// elsewhere as that reference, anything else as its value; with one more holder of either.
pub(super) fn taken_slot(b: &mut Blocks, s: Slot) -> Slot {
    match s {
        Slot::Ref(c) if b.holders(c) > 1 => {
            b.share_cell(c);
            Slot::Ref(c)
        }
        s => {
            let v = b.deref(s);
            b.share(v);
            Slot::Val(v)
        }
    }
}

/// Appends slot `s` to array `r`, taking the caller's holder of it.
fn push_taken(b: &mut Blocks, r: ArrayRef, s: Slot, line: u32) -> Result<(), Refusal> {
    match s {
        Slot::Ref(c) => b.push_ref(r, c, line),
        Slot::Val(v) => b.push(r, v, line).map(|_| ()),
    }
}

/// A copy of `a` apart from it, as PHP copies an array to give it back: its pointer where it is
/// and its next key with it.
fn copy_of(b: &mut Blocks, a: ArrayRef) -> ArrayRef {
    b.copy_apart(b.current_block(), a)
}

/// A copy of `a`, as `copy_of` makes it, with each element whose position (in `a`'s order) is not
/// in `keep` taken out, as `unset` takes one out.
fn copy_keeping(b: &mut Blocks, a: ArrayRef, keep: &[usize]) -> Value {
    let new = copy_of(b, a);
    let keep: HashSet<usize> = keep.iter().copied().collect();
    for (i, (k, _)) in b.slots(a).into_iter().enumerate() {
        if !keep.contains(&i)
            && let Some(old) = b.remove(new, k)
        {
            b.release_slot_held(old);
        }
    }
    Value::Array(new)
}

/// The arrays a variadic built-in is given, each an array (the signature checks it).
fn arrays(args: &[Value], least: usize, name: &str, line: u32) -> Result<Vec<ArrayRef>, Refusal> {
    arity(args, least, usize::MAX, name, line)?;
    args.iter().map(|&v| array_arg(v, name, line)).collect()
}

/// The key a value becomes where PHP writes it as a string and keys an array by it, as
/// `array_combine`, `array_fill_keys` and the like do: an int stays an int, and anything else is
/// its string, a decimal int string becoming that int, an array `Array` with PHP's warning. An
/// object with `__toString` whp does not call here; any other object PHP throws for.
fn string_key(b: &mut Blocks, v: Value, line: u32) -> Result<Key, Refusal> {
    match v {
        Value::Int(i) => Ok(Key::Int(i)),
        Value::Str(s) => Ok(match int_key(b.bytes(s)) {
            Some(i) => Key::Int(i),
            None => Key::Str(s),
        }),
        Value::Object(o) if stringable(b, o) => Err(Refusal::at(UNCALLED_TO_STRING, line)),
        Value::Object(o) => Err(not_a_string(b, o, line)),
        v => {
            let t = text(b, text_piece(b, v, line)?).into_owned();
            Ok(match int_key(&t) {
                Some(i) => Key::Int(i),
                None => Key::Str(b.adopt(b.current_block(), t)),
            })
        }
    }
}

/// What PHP throws for an object of a class with no `__toString` written as a string.
fn not_a_string(b: &Blocks, o: ObjRef, line: u32) -> Refusal {
    let mut m = b"Object of class ".to_vec();
    m.extend_from_slice(&b.class_of(o).name);
    m.extend_from_slice(b" could not be converted to string");
    Refusal::throws(b"Error", m, line)
}

// ---------------------------------------------------------------------------------------------
// Keys

/// `array_change_key_case($a, $case)`: each string key in lower case (`CASE_LOWER`, 0) or upper
/// case (any other), A to Z only. Where two keys become one, the later value stands in the
/// earlier one's place.
pub(super) fn array_change_key_case(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 2, "array_change_key_case", line)?;
    let a = array_arg(args[0], "array_change_key_case", line)?;
    let upper = match args.get(1) {
        None => false,
        Some(&v) => int_arg(b, v, line)? != 0,
    };
    let mut m = Making::default();
    for (k, s) in b.slots(a) {
        let k = match k {
            Key::Str(s) => {
                let mut t = b.bytes(s).to_vec();
                match upper {
                    true => t.make_ascii_uppercase(),
                    false => t.make_ascii_lowercase(),
                }
                match t == b.bytes(s) {
                    true => Key::Str(s),
                    false => Key::Str(b.adopt(b.current_block(), t)),
                }
            }
            k => k,
        };
        m.put(b, k, Item::Slot(s));
    }
    Ok(Value::Array(build(b, m, line)?))
}

/// `array_key_first($a)` and `array_key_last($a)`: the first or last key, or null.
pub(super) fn array_key_first(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "array_key_first", line)?;
    let a = array_arg(args[0], "array_key_first", line)?;
    Ok(b.slots(a).first().map_or(Value::Null, |&(k, _)| k.value()))
}

pub(super) fn array_key_last(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "array_key_last", line)?;
    let a = array_arg(args[0], "array_key_last", line)?;
    Ok(b.slots(a).last().map_or(Value::Null, |&(k, _)| k.value()))
}

/// `array_first($a)` and `array_last($a)`: the first or last value, or null.
pub(super) fn array_first(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "array_first", line)?;
    let a = array_arg(args[0], "array_first", line)?;
    let v = b.entries(a).first().map_or(Value::Null, |&(_, v)| v);
    b.share(v);
    Ok(v)
}

pub(super) fn array_last(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "array_last", line)?;
    let a = array_arg(args[0], "array_last", line)?;
    let v = b.entries(a).last().map_or(Value::Null, |&(_, v)| v);
    b.share(v);
    Ok(v)
}

/// `array_is_list($a)`: whether its keys are 0, 1, 2, … in order.
pub(super) fn array_is_list(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "array_is_list", line)?;
    let a = array_arg(args[0], "array_is_list", line)?;
    let list = b
        .slots(a)
        .iter()
        .enumerate()
        .all(|(i, &(k, _))| matches!(k, Key::Int(n) if n == i as i64));
    Ok(Value::Bool(list))
}

/// `key_exists($key, $a)`, `array_key_exists`'s other name: whether the array holds the key, read
/// as an index reads it, a bool as its int. A null key PHP deprecates, and so is refused.
pub(super) fn key_exists(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 2, 2, "key_exists", line)?;
    let a = array_arg(args[1], "key_exists", line)?;
    let k = match args[0] {
        Value::Null => {
            return Err(Refusal::at(
                "key_exists() given null as a key, which PHP deprecates",
                line,
            ));
        }
        Value::Bool(x) => Key::Int(x as i64),
        v => to_key(b, v, line)?,
    };
    Ok(Value::Bool(b.get(a, k).is_some()))
}

/// `array_flip($a)`: each value a key, its key the value; a later value's key stands in the
/// earlier one's place. A value that is no int or string PHP warns about.
pub(super) fn array_flip(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "array_flip", line)?;
    let a = array_arg(args[0], "array_flip", line)?;
    let mut m = Making::default();
    for (k, v) in b.entries(a) {
        let to = match v {
            Value::Int(_) | Value::Str(_) => to_key(b, v, line)?,
            _ => {
                return Err(Refusal::at(
                    "array_flip() of a value that is no int or string, which PHP warns about",
                    line,
                ));
            }
        };
        m.put(b, to, Item::Made(k.value()));
    }
    Ok(Value::Array(build(b, m, line)?))
}

/// `array_count_values($a)`: each value a key, how often it is there the value. A value that is
/// no int or string PHP warns about.
pub(super) fn array_count_values(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "array_count_values", line)?;
    let a = array_arg(args[0], "array_count_values", line)?;
    let mut m = Making::default();
    for (_, v) in b.entries(a) {
        let k = match v {
            Value::Int(_) | Value::Str(_) => to_key(b, v, line)?,
            _ => {
                return Err(Refusal::at(
                    "array_count_values() of a value that is no int or string, which PHP warns about",
                    line,
                ));
            }
        };
        match m.get_mut(b, k) {
            Some(Item::Made(Value::Int(n))) => *n += 1,
            _ => {
                m.put(b, k, Item::Made(Value::Int(1)));
            }
        }
    }
    Ok(Value::Array(build(b, m, line)?))
}

/// `array_fill_keys($keys, $value)`: the value under each key, as a string keys an array.
pub(super) fn array_fill_keys(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 2, 2, "array_fill_keys", line)?;
    let keys = array_arg(args[0], "array_fill_keys", line)?;
    let mut ks = Vec::new();
    for (_, v) in b.entries(keys) {
        ks.push(string_key(b, v, line)?);
    }
    let mut m = Making::default();
    for k in ks {
        m.put(b, k, Item::Plain(args[1]));
    }
    Ok(Value::Array(build(b, m, line)?))
}

/// `array_combine($keys, $values)`: each value under the key at its position, the keys as a
/// string keys an array; as many of each, or PHP throws.
pub(super) fn array_combine(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 2, 2, "array_combine", line)?;
    let keys = array_arg(args[0], "array_combine", line)?;
    let values = array_arg(args[1], "array_combine", line)?;
    if b.len(keys) != b.len(values) {
        return Err(Refusal::throws(
            VALUE_ERROR,
            "array_combine(): Argument #1 ($keys) and argument #2 ($values) must have the same number of elements",
            line,
        ));
    }
    let mut ks = Vec::new();
    for (_, v) in b.entries(keys) {
        ks.push(string_key(b, v, line)?);
    }
    let mut m = Making::default();
    for (k, (_, s)) in ks.into_iter().zip(b.slots(values)) {
        m.put(b, k, Item::Slot(s));
    }
    Ok(Value::Array(build(b, m, line)?))
}

// ---------------------------------------------------------------------------------------------
// Chunks, columns, padding

/// `array_chunk($a, $length, $preserve_keys)`: the elements in arrays of the length, the last
/// holding what is left; each a list numbered from 0, string keys too, unless `$preserve_keys`.
pub(super) fn array_chunk(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 2, 3, "array_chunk", line)?;
    let a = array_arg(args[0], "array_chunk", line)?;
    let length = int_arg(b, args[1], line)?;
    let keep = match args.get(2) {
        None => false,
        Some(&v) => bool_arg(b, v, "array_chunk", line)?,
    };
    if length < 1 {
        return Err(Refusal::throws(
            VALUE_ERROR,
            "array_chunk(): Argument #2 ($length) must be greater than 0",
            line,
        ));
    }
    let n = b.len(a);
    let length = usize::try_from(length).unwrap_or(usize::MAX).min(n.max(1));
    let slots = b.slots(a);
    let out = b.new_array(b.current_block());
    for part in slots.chunks(length) {
        let mut m = Making::default();
        for &(k, s) in part {
            match keep {
                true => m.put(b, k, Item::Slot(s)),
                false => m.push(b, Item::Slot(s), line)?,
            }
        }
        let chunk = build(b, m, line)?;
        b.push(out, Value::Array(chunk), line)?;
    }
    Ok(Value::Array(out))
}

/// `array_pad($a, $length, $value)`: the array filled out with the value to the length's size, at
/// the end where the length is positive and at the start where it is negative. String keys are
/// kept, int keys numbered from 0; an array already as long is given back itself.
pub(super) fn array_pad(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 3, 3, "array_pad", line)?;
    let a = array_arg(args[0], "array_pad", line)?;
    let length = int_arg(b, args[1], line)?;
    if length.unsigned_abs() > PHP_PADS {
        return Err(Refusal::throws(
            VALUE_ERROR,
            "array_pad(): Argument #2 ($length) must not exceed the maximum allowed array size",
            line,
        ));
    }
    let n = b.len(a);
    let want = length.unsigned_abs() as usize;
    // Nothing to fill out: the array itself.
    if want <= n {
        b.share(Value::Array(a));
        return Ok(Value::Array(a));
    }
    b.array_fits(want as u64, line)?;
    let pads = want - n;
    let mut m = Making::default();
    let fill = |b: &mut Blocks, m: &mut Making| -> Result<(), Refusal> {
        for _ in 0..pads {
            m.push(b, Item::Plain(args[2]), line)?;
        }
        Ok(())
    };
    if length < 0 {
        fill(b, &mut m)?;
    }
    for (k, s) in b.slots(a) {
        match k {
            Key::Int(_) => m.push(b, Item::Slot(s), line)?,
            k => m.put(b, k, Item::Slot(s)),
        }
    }
    if length > 0 {
        fill(b, &mut m)?;
    }
    Ok(Value::Array(build(b, m, line)?))
}

/// The longest `array_pad` makes before PHP throws, as its error words it: past this length it
/// throws, at it or below it runs, read off the oracle (PHP 8.5.13).
const PHP_PADS: u64 = 1 << 30;

/// `array_column($rows, $column_key, $index_key)`: of each row that is an array or an object,
/// its value under the column key (the whole row where the key is null), keyed by its value under
/// the index key where it has one and appended otherwise. A row without the column is left out.
/// An object's property is read only where whp knows what the calling code sees of it.
pub(super) fn array_column(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 2, 3, "array_column", line)?;
    let rows = array_arg(args[0], "array_column", line)?;
    let column = args[1];
    let index = args.get(2).copied().unwrap_or(Value::Null);
    let mut picks: Vec<(Option<Key>, Value)> = Vec::new();
    for (_, row) in b.entries(rows) {
        let value = match column {
            Value::Null => Some(row),
            c => cell(b, row, c, line)?,
        };
        let Some(value) = value else {
            continue;
        };
        let at = match index {
            Value::Null => None,
            i => match cell(b, row, i, line)? {
                None => None,
                Some(k) => Some(offset(b, k, line)?),
            },
        };
        picks.push((at, value));
    }
    let mut m = Making::default();
    for (at, v) in picks {
        match at {
            Some(k) => m.put(b, k, Item::Plain(v)),
            // PHP leaves out, without a word, a row it has no next key to append under.
            None if m.full => {}
            None => m.push(b, Item::Plain(v), line)?,
        }
    }
    Ok(Value::Array(build(b, m, line)?))
}

/// What `array_column` reads of a row under `key`: an array's element, or an object's property
/// as code outside its class sees it; none where the row has none, or is neither.
fn cell(b: &Blocks, row: Value, key: Value, line: u32) -> Result<Option<Value>, Refusal> {
    match row {
        Value::Array(r) => {
            let k = match key {
                Value::Int(i) => Key::Int(i),
                Value::Str(s) => match int_key(b.bytes(s)) {
                    Some(i) => Key::Int(i),
                    None => Key::Str(s),
                },
                _ => {
                    return Err(Refusal::at(
                        "array_column() by a key that is no int or string",
                        line,
                    ));
                }
            };
            Ok(b.get(r, k))
        }
        Value::Object(o) => {
            let name: Vec<u8> = match key {
                Value::Int(i) => Text::of_int(i).bytes().to_vec(),
                Value::Str(s) => b.bytes(s).to_vec(),
                _ => {
                    return Err(Refusal::at(
                        "array_column() by a key that is no int or string",
                        line,
                    ));
                }
            };
            let class = b.class_of(o);
            if b.has_state(o)
                || class.method(b"__get").is_some()
                || class.method(b"__isset").is_some()
            {
                return Err(Refusal::at(
                    "array_column() of an object whose class reads its properties its own way",
                    line,
                ));
            }
            for (k, s) in b.object_props(o) {
                let shown = match k {
                    Key::Str(s) => b.bytes(s).to_vec(),
                    Key::Int(i) => Text::of_int(i).bytes().to_vec(),
                };
                let (plain, mark) = unmarked(&shown);
                if plain != &name[..] {
                    continue;
                }
                if mark.is_some() {
                    return Err(Refusal::at(
                        "array_column() of a property that is not public, which PHP reads as the calling code sees it",
                        line,
                    ));
                }
                return Ok(Some(b.deref(s)));
            }
            Ok(None)
        }
        _ => Ok(None),
    }
}

/// A value used as the key of an element, as `$a[$k] = …` takes it: an array or an object PHP
/// throws for.
fn offset(b: &Blocks, k: Value, line: u32) -> Result<Key, Refusal> {
    match k {
        Value::Array(_) | Value::Object(_) => {
            let m = format!(
                "Cannot access offset of type {} on array",
                String::from_utf8_lossy(&crate::types::given(b, k))
            );
            Err(Refusal::throws(TYPE_ERROR, m, line))
        }
        Value::Null => Err(Refusal::at(
            "null as an array key, which PHP deprecates",
            line,
        )),
        k => to_key(b, k, line),
    }
}

// ---------------------------------------------------------------------------------------------
// Differences and intersections

/// Which of the six a call is: by value, by key and value, or by key; the difference or the
/// intersection.
#[derive(Clone, Copy, PartialEq)]
enum By {
    Value,
    Assoc,
    Key,
}

pub(super) fn array_diff(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    set_op(b, args, "array_diff", By::Value, false, line)
}

pub(super) fn array_diff_assoc(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    set_op(b, args, "array_diff_assoc", By::Assoc, false, line)
}

pub(super) fn array_diff_key(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    set_op(b, args, "array_diff_key", By::Key, false, line)
}

pub(super) fn array_intersect(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    set_op(b, args, "array_intersect", By::Value, true, line)
}

pub(super) fn array_intersect_assoc(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    set_op(b, args, "array_intersect_assoc", By::Assoc, true, line)
}

pub(super) fn array_intersect_key(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    set_op(b, args, "array_intersect_key", By::Key, true, line)
}

/// A value as the six compare it, as its string; an array PHP warns about, an object whp does
/// not write as a string here.
fn compared_text(b: &Blocks, v: Value, name: &str, line: u32) -> Result<Vec<u8>, Refusal> {
    match v {
        Value::Array(_) => Err(Refusal::at(
            format!("{name}() comparing an array as a string, which PHP warns about"),
            line,
        )),
        Value::Object(_) => Err(Refusal::at(
            format!("{name}() comparing an object as a string, which PHP converts its own way"),
            line,
        )),
        v => Ok(text(b, text_piece(b, v, line)?).into_owned()),
    }
}

/// The six: the elements of the first array, each under its key, that are in none of the others
/// (the difference) or in every one of them (the intersection), by their values compared as
/// strings, by their keys, or by both. Where PHP writes as strings values whp does not, so that
/// PHP warns or throws, the call is refused: by value, wherever any array holds one, unless the
/// first array is empty or nothing is compared; by key and value, wherever a key is compared.
/// By value, PHP gives back the intersection as a copy of the first array with the elements not in
/// the others taken out, and the difference as the first array itself where it holds elements and
/// no other array holds any; a new array otherwise.
fn set_op(
    b: &mut Blocks,
    args: &[Value],
    name: &str,
    by: By,
    intersect: bool,
    line: u32,
) -> Result<Value, Refusal> {
    let all = arrays(args, 1, name, line)?;
    let (first, others) = all.split_first().expect("the signature's one array");
    let first = *first;
    let copy = by == By::Value
        && (intersect || (b.len(first) > 0 && others.iter().all(|&o| b.len(o) == 0)));
    let keep: Vec<usize> = match by {
        By::Key => {
            let sets: Vec<HashSet<Owned>> = others
                .iter()
                .map(|&o| b.slots(o).iter().map(|&(k, _)| owned(b, k)).collect())
                .collect();
            let slots = b.slots(first);
            (0..slots.len())
                .filter(|&i| {
                    let k = owned(b, slots[i].0);
                    match intersect {
                        true => sets.iter().all(|s| s.contains(&k)),
                        false => !sets.iter().any(|s| s.contains(&k)),
                    }
                })
                .collect()
        }
        By::Value => {
            let quiet = (b.len(first) == 0 && (intersect || !copy))
                || (intersect
                    && (others.is_empty() || (others.len() == 1 && b.len(others[0]) == 0)));
            if quiet {
                match intersect && others.is_empty() {
                    true => (0..b.len(first)).collect(),
                    false => Vec::new(),
                }
            } else {
                let mut sets: Vec<HashSet<Vec<u8>>> = Vec::new();
                for &o in others {
                    let mut set = HashSet::new();
                    for (_, v) in b.entries(o) {
                        set.insert(compared_text(b, v, name, line)?);
                    }
                    sets.push(set);
                }
                let mut keep = Vec::new();
                for (i, (_, v)) in b.entries(first).into_iter().enumerate() {
                    let t = compared_text(b, v, name, line)?;
                    let kept = match intersect {
                        true => sets.iter().all(|s| s.contains(&t)),
                        false => !sets.iter().any(|s| s.contains(&t)),
                    };
                    if kept {
                        keep.push(i);
                    }
                }
                keep
            }
        }
        // Each other array in turn, until one decides: the difference keeps an element no other
        // array holds equal under its key, the intersection one every other array does.
        By::Assoc => {
            let mut keep = Vec::new();
            'entries: for (i, (k, v)) in b.entries(first).into_iter().enumerate() {
                for &o in others {
                    let equal = match b.get(o, k) {
                        None => false,
                        Some(w) => {
                            compared_text(b, v, name, line)? == compared_text(b, w, name, line)?
                        }
                    };
                    if equal != intersect {
                        continue 'entries;
                    }
                }
                keep.push(i);
            }
            keep
        }
    };
    // The difference from nothing is the first array itself.
    if copy && !intersect {
        b.share(Value::Array(first));
        return Ok(Value::Array(first));
    }
    if copy {
        return Ok(copy_keeping(b, first, &keep));
    }
    let new = picked(b, first, keep.into_iter(), true, line)?;
    Ok(Value::Array(new))
}

// ---------------------------------------------------------------------------------------------
// Merges and replacements

/// How deep the recursive merges and replacements walk arrays inside arrays before whp refuses:
/// its own walk is on the thread's stack.
const MERGED_DEPTH: usize = 512;

/// `array_merge(...$arrays)`: the elements of each array in turn, int keys numbered from 0 and a
/// later string key's value standing in the earlier one's place.
pub(super) fn array_merge(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let all = arrays(args, 0, "array_merge", line)?;
    let total = merged_total(b, &all, line)?;
    let maybe = match merged_as_is(b, &all, "array_merge", line)? {
        Merged::Itself(one) => {
            b.share(Value::Array(one));
            return Ok(Value::Array(one));
        }
        Merged::New(maybe) => maybe,
    };
    // PHP makes room for every element given before it merges them.
    b.array_fits_now(total, args, line)?;
    let mut m = Making::default();
    for a in all {
        for (k, s) in b.slots(a) {
            match k {
                Key::Int(_) => m.push(b, Item::Slot(s), line)?,
                k => m.put(b, k, Item::Slot(s)),
            }
        }
    }
    let new = build(b, m, line)?;
    if let Some(one) = maybe {
        b.held_as(new, one);
    }
    Ok(Value::Array(new))
}

/// The most elements the merges take from the arrays they are given, all told, before PHP
/// throws.
const MERGED_MOST: u64 = 1 << 30;

/// How many elements the arrays a merge is given hold, all told: PHP throws where it reaches
/// `MERGED_MOST`, before it merges any.
fn merged_total(b: &Blocks, all: &[ArrayRef], line: u32) -> Result<u64, Refusal> {
    let total = all.iter().map(|&a| b.len(a) as u64).sum::<u64>();
    if total >= MERGED_MOST {
        return Err(Refusal::throws(
            b"Error",
            format!("The total number of elements must be lower than {MERGED_MOST}"),
            line,
        ));
    }
    Ok(total)
}

/// What PHP gives back of the arrays a merge is given: one of them itself, or a new array, which
/// PHP may hold as the one named.
enum Merged {
    Itself(ArrayRef),
    New(Option<ArrayRef>),
}

/// Where PHP gives back, of two arrays merged, one of them itself: the other is empty (the second
/// is looked at first), and this one holds no int key or is a list PHP holds as one. A new array
/// otherwise; and where this one is a list whp does not know PHP holds as one, a new array that PHP
/// may hold as it, refused where the two would differ, by the pointer or the next key.
fn merged_as_is(b: &Blocks, all: &[ArrayRef], name: &str, line: u32) -> Result<Merged, Refusal> {
    let &[x, y] = all else {
        return Ok(Merged::New(None));
    };
    let one = match (b.len(x), b.len(y)) {
        (0, _) => y,
        (_, 0) => x,
        _ => return Ok(Merged::New(None)),
    };
    let slots = b.slots(one);
    if b.packed(one) || !slots.iter().any(|&(k, _)| matches!(k, Key::Int(_))) {
        return Ok(Merged::Itself(one));
    }
    let list = slots
        .iter()
        .enumerate()
        .all(|(i, &(k, _))| matches!(k, Key::Int(n) if n == i as i64));
    if !list {
        return Ok(Merged::New(None));
    }
    if b.pointer_at_first(one) && b.next_key(one) == Some(slots.len() as i64) {
        return Ok(Merged::New(Some(one)));
    }
    Err(Refusal::at(
        format!("{name}() of a list and an empty array, which PHP gives back as it holds the list"),
        line,
    ))
}

/// `array_replace($a, ...$replacements)`: a copy of the first array with each replacement's
/// elements put under their keys in turn, a key already there keeping its place.
pub(super) fn array_replace(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let all = arrays(args, 1, "array_replace", line)?;
    let (first, rest) = all.split_first().expect("the signature's one array");
    let new = copy_of(b, *first);
    for &a in rest {
        for (k, s) in b.slots(a) {
            let s = taken_slot(b, s);
            b.replace(new, k, s, line)?;
        }
    }
    Ok(Value::Array(new))
}

/// What the recursive merges meet where an array holds itself: PHP warns, or stops where its own
/// walk does.
fn merged_itself(name: &str, line: u32) -> Refusal {
    Refusal::at(format!("{name}() of an array that holds itself"), line)
}

/// What the recursive merges meet past `MERGED_DEPTH`.
fn merged_too_deep(name: &str, line: u32) -> Refusal {
    Refusal::at(
        format!("{name}() of arrays nested deeper than whp walks"),
        line,
    )
}

/// `array_merge_recursive(...$arrays)`: as `array_merge`, except that where a later array has a
/// string key the made array has already, the two values are merged into a copy of the earlier:
/// one that is not an array as an array holding it, the later appended to it, or merged into it as
/// these are where it is an array.
pub(super) fn array_merge_recursive(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let all = arrays(args, 0, "array_merge_recursive", line)?;
    let total = merged_total(b, &all, line)?;
    let maybe = match merged_as_is(b, &all, "array_merge_recursive", line)? {
        Merged::Itself(one) => {
            b.share(Value::Array(one));
            return Ok(Value::Array(one));
        }
        Merged::New(maybe) => maybe,
    };
    // The merged array holds every element given, or arrays holding them.
    b.array_fits_now(total, args, line)?;
    let new = b.new_array(b.current_block());
    let mut path = Vec::new();
    for a in all {
        // What PHP throws partway lets go of what was made.
        if let Err(e) = merge_into(b, new, a, &mut path, line) {
            b.release_temp(Value::Array(new));
            return Err(e);
        }
    }
    if let Some(one) = maybe {
        b.held_as(new, one);
    }
    Ok(Value::Array(new))
}

/// Merges array `a`'s elements into array `into`, as `array_merge_recursive` merges them, `path`
/// the arrays merged into around it, each as it was before it was copied (none for one made of
/// a value that was no array). Where a string key
/// meets one an array being merged into holds, PHP throws; an object (but a closure) that meets
/// another value is taken as `(array)` takes it.
fn merge_into(
    b: &mut Blocks,
    into: ArrayRef,
    a: ArrayRef,
    path: &mut Vec<Option<ArrayRef>>,
    line: u32,
) -> Result<(), Refusal> {
    const NAME: &str = "array_merge_recursive";
    if path.len() >= MERGED_DEPTH {
        return Err(merged_too_deep(NAME, line));
    }
    for (k, s) in b.slots(a) {
        let Key::Str(_) = k else {
            let s = taken_slot(b, s);
            push_taken(b, into, s, line)?;
            continue;
        };
        let (inner, from) = match b.get(into, k) {
            None => {
                let s = taken_slot(b, s);
                b.replace(into, k, s, line)?;
                continue;
            }
            Some(Value::Array(d)) => {
                if path.contains(&Some(d)) {
                    return Err(Refusal::throws(b"Error", "Recursion detected", line));
                }
                (copy_of(b, d), Some(d))
            }
            Some(Value::Object(o)) if b.closure(o).is_none() => {
                (b.object_to_array(o, b.current_block(), line)?, None)
            }
            Some(v) => {
                let w = b.new_array(b.current_block());
                b.share(v);
                b.push(w, v, line)?;
                (w, None)
            }
        };
        let merged = match b.deref(s) {
            Value::Array(more) => {
                path.push(from);
                let merged = merge_into(b, inner, more, path, line);
                path.pop();
                merged
            }
            Value::Object(o) if b.closure(o).is_none() => {
                match b.object_to_array(o, b.current_block(), line) {
                    Ok(more) => {
                        path.push(from);
                        let merged = merge_into(b, inner, more, path, line);
                        path.pop();
                        b.release_temp(Value::Array(more));
                        merged
                    }
                    Err(e) => Err(e),
                }
            }
            v => {
                b.share(v);
                b.push(inner, v, line).map(|_| ())
            }
        };
        if let Err(e) = merged {
            b.release_temp(Value::Array(inner));
            return Err(e);
        }
        b.replace(into, k, Slot::Val(Value::Array(inner)), line)?;
    }
    Ok(())
}

/// `array_replace_recursive($a, ...$replacements)`: as `array_replace`, except that where both
/// the value there and the replacement's are arrays, the replacement's is replaced into a copy of
/// the other as these are.
pub(super) fn array_replace_recursive(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let all = arrays(args, 1, "array_replace_recursive", line)?;
    let (first, rest) = all.split_first().expect("the signature's one array");
    let new = copy_of(b, *first);
    let mut path = Vec::new();
    for &a in rest {
        if let Err(e) = replace_into(b, new, a, &mut path, line) {
            b.release_temp(Value::Array(new));
            return Err(e);
        }
    }
    Ok(Value::Array(new))
}

/// Replaces array `a`'s elements into array `into`, as `array_replace_recursive` replaces them,
/// `path` the arrays being replaced around it.
fn replace_into(
    b: &mut Blocks,
    into: ArrayRef,
    a: ArrayRef,
    path: &mut Vec<ArrayRef>,
    line: u32,
) -> Result<(), Refusal> {
    const NAME: &str = "array_replace_recursive";
    if path.contains(&a) {
        return Err(merged_itself(NAME, line));
    }
    if path.len() >= MERGED_DEPTH {
        return Err(merged_too_deep(NAME, line));
    }
    path.push(a);
    for (k, s) in b.slots(a) {
        match (b.deref(s), b.get(into, k)) {
            (Value::Array(more), Some(Value::Array(d))) => {
                if path.contains(&d) {
                    return Err(merged_itself(NAME, line));
                }
                let inner = copy_of(b, d);
                if let Err(e) = replace_into(b, inner, more, path, line) {
                    b.release_temp(Value::Array(inner));
                    return Err(e);
                }
                b.replace(into, k, Slot::Val(Value::Array(inner)), line)?;
            }
            _ => {
                let s = taken_slot(b, s);
                b.replace(into, k, s, line)?;
            }
        }
    }
    path.pop();
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// The product

/// `array_product($a)`: the values multiplied as `*` multiplies them, from int 1: bools and null
/// as 0 or 1, numeric strings as their numbers, an int product past the int range as a float. A
/// string that is no number, an array or an object PHP warns about.
pub(super) fn array_product(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "array_product", line)?;
    let a = array_arg(args[0], "array_product", line)?;
    let mut product = Num::Int(1);
    for (_, v) in b.entries(a) {
        let n = match v {
            Value::Null => Num::Int(0),
            Value::Bool(x) => Num::Int(x as i64),
            Value::Int(i) => Num::Int(i),
            Value::Float(x) => Num::Float(x),
            Value::Str(s) => match numeric(b.bytes(s)) {
                Numeric::Int(i) => Num::Int(i),
                Numeric::Float(x) => Num::Float(x),
                _ => {
                    return Err(Refusal::at(
                        "array_product() of a string that is not a number, which PHP warns about",
                        line,
                    ));
                }
            },
            Value::Array(_) | Value::Object(_) => {
                return Err(Refusal::at(
                    format!(
                        "array_product() of an {} inside, which PHP warns about",
                        type_name(v)
                    ),
                    line,
                ));
            }
        };
        product = match (product, n) {
            (Num::Int(x), Num::Int(y)) => x
                .checked_mul(y)
                .map_or(Num::Float(x as f64 * y as f64), Num::Int),
            (x, y) => Num::Float(x.float() * y.float()),
        };
    }
    Ok(product.value())
}

// ---------------------------------------------------------------------------------------------
// The unique values

/// The flags `array_unique` compares by, as PHP reads them: the case flag (8) taken off, 1
/// numbers, 2 strings, 5 the locale's strings and 6 natural order, and anything else `<=>`.
const SORT_NUMERIC: i64 = 1;
const SORT_LOCALE_STRING: i64 = 5;
const SORT_NATURAL: i64 = 6;
const SORT_FLAG_CASE: i64 = 8;

/// `array_unique($a, $flags)`: each element whose value no element before it equals, under its
/// key: by their strings (`SORT_STRING`, the default, and `SORT_LOCALE_STRING`, the request's
/// locale being C), A to Z folded where the case flag is set with `SORT_STRING`; as numbers
/// (`SORT_NUMERIC`); or by `<=>` (`SORT_REGULAR` and any other flag), only where the values are
/// of a kind `<=>` puts in one order whatever order they come in. An array of fewer than two
/// elements is compared not at all, and given back itself. `SORT_STRING` alone makes a new
/// array; PHP gives back a copy with the rest taken out under any other flag.
pub(super) fn array_unique(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    const NAME: &str = "array_unique";
    arity(args, 1, 2, NAME, line)?;
    let a = array_arg(args[0], NAME, line)?;
    let flags = match args.get(1) {
        None => SORT_STRING,
        Some(&v) => int_arg(b, v, line)?,
    };
    let values: Vec<Value> = b.entries(a).into_iter().map(|(_, v)| v).collect();
    if values.len() < 2 {
        b.share(Value::Array(a));
        return Ok(Value::Array(a));
    }
    let base = flags & !SORT_FLAG_CASE;
    let keep: Vec<usize> = match base {
        SORT_STRING | SORT_LOCALE_STRING => {
            let fold = base == SORT_STRING && flags & SORT_FLAG_CASE != 0;
            let mut seen = HashSet::new();
            let mut keep = Vec::new();
            for (i, &v) in values.iter().enumerate() {
                let mut t = compared_text(b, v, NAME, line)?;
                if fold {
                    t.make_ascii_lowercase();
                }
                if seen.insert(t) {
                    keep.push(i);
                }
            }
            keep
        }
        SORT_NUMERIC => {
            let mut xs = Vec::new();
            for &v in &values {
                let x = match v {
                    Value::Object(_) => {
                        return Err(Refusal::at(
                            "array_unique() comparing an object as a number, which PHP warns about",
                            line,
                        ));
                    }
                    v => to_float(b, v, line)?,
                };
                if x.is_nan() {
                    return Err(Refusal::at(OWN_ALGORITHM, line));
                }
                xs.push(x);
            }
            // Each number by its bits, a zero with either sign as one.
            let mut seen = HashSet::new();
            let mut keep = Vec::new();
            for (i, x) in xs.iter().enumerate() {
                if seen.insert((x + 0.0).to_bits()) {
                    keep.push(i);
                }
            }
            keep
        }
        SORT_NATURAL => {
            return Err(Refusal::at(
                "array_unique() with SORT_NATURAL, whose natural order whp does not compare yet",
                line,
            ));
        }
        _ => {
            if !orders(b, &values, false) {
                return Err(Refusal::at(OWN_ALGORITHM, line));
            }
            let mut order: Vec<usize> = (0..values.len()).collect();
            let mut failed = None;
            let noted = b.noted_len();
            order.sort_by(|&i, &j| match compare(b, values[i], values[j], line) {
                Ok(Some(o)) => o,
                Ok(None) => {
                    failed.get_or_insert_with(|| Refusal::at(OWN_ALGORITHM, line));
                    Ordering::Equal
                }
                Err(e) => {
                    failed.get_or_insert(e);
                    Ordering::Equal
                }
            });
            if let Some(e) = failed {
                return Err(e);
            }
            // What a comparison raised hangs on which pairs PHP's own algorithm compares.
            if b.noted_len() != noted {
                b.unnote(noted);
                return Err(Refusal::at(OWN_ALGORITHM, line));
            }
            let mut keep = Vec::new();
            let mut run: Option<usize> = None;
            for &i in &order {
                let same = match run {
                    Some(r) => compare(b, values[r], values[i], line)? == Some(Ordering::Equal),
                    None => false,
                };
                if !same {
                    run = Some(i);
                    keep.push(i);
                }
            }
            keep.sort_unstable();
            keep
        }
    };
    // `SORT_STRING` alone makes a new array; every other flag a copy with the rest taken out.
    if flags != SORT_STRING {
        return Ok(copy_keeping(b, a, &keep));
    }
    let new = picked(b, a, keep.into_iter(), true, line)?;
    Ok(Value::Array(new))
}

// ---------------------------------------------------------------------------------------------
// range

/// The most elements PHP's `range` counts before it throws, as its errors word it.
const PHP_RANGES: u64 = 1 << 30;

fn range_error(m: impl Into<Vec<u8>>, line: u32) -> Refusal {
    Refusal::throws(VALUE_ERROR, m, line)
}

/// What PHP names a number that is not finite in `range`'s errors.
fn not_finite(x: f64) -> &'static str {
    if x.is_nan() { "NAN" } else { "INF" }
}

/// What `range` reads of a bound: a number, or a byte where both bounds are one byte each.
#[derive(Clone, Copy)]
enum End {
    Int(i64),
    Float(f64),
}

/// The single bytes `range` gives elements of.
static BYTES: [u8; 256] = {
    let mut t = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        t[i] = i as u8;
        i += 1;
    }
    t
};

/// `range($start, $end, $step)`: the values from the start to the end, by the step's size in the
/// start's direction. Two strings of one byte each give bytes, by a whole step (two digits by any
/// other step are the numbers they read as); ints, and numeric strings that
/// read as ints, give ints, where the step is whole; anything else gives floats, the start plus
/// each multiple of the step, as many as PHP makes room for and none past the end. A string that
/// is no number otherwise, or empty, PHP warns about.
pub(super) fn range(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 2, 3, "range", line)?;
    // The step first.
    let step = match args.get(2).copied().unwrap_or(Value::Int(1)) {
        Value::Bool(x) => End::Int(x as i64),
        Value::Int(i) => End::Int(i),
        Value::Float(x) => End::Float(x),
        _ => return Err(Refusal::at("range() given a step that is no number", line)),
    };
    if let End::Float(x) = step
        && !x.is_finite()
    {
        return Err(range_error(
            format!(
                "range(): Argument #3 ($step) must be a finite number, {} provided",
                not_finite(x)
            ),
            line,
        ));
    }
    if matches!(step, End::Int(0)) || matches!(step, End::Float(x) if x == 0.0) {
        return Err(range_error(
            "range(): Argument #3 ($step) cannot be 0",
            line,
        ));
    }
    if matches!(step, End::Int(i64::MIN)) {
        return Err(range_error(
            "range(): Argument #3 ($step) must be greater than -9223372036854775808",
            line,
        ));
    }
    // A float step that is whole and an int, taken as that int.
    let int_step = match step {
        End::Int(i) => Some(i),
        End::Float(x) if x.fract() == 0.0 && x > i64::MIN as f64 && x < -(i64::MIN as f64) => {
            Some(x as i64)
        }
        End::Float(_) => None,
    };
    let (start, end) = (args[0], args[1]);
    let byte = |b: &Blocks, v: Value| match v {
        Value::Str(s) if b.bytes(s).len() == 1 => Some(b.bytes(s)[0]),
        _ => None,
    };
    // Two digits by a step that is not whole are the numbers they read as.
    if let (Some(x), Some(y)) = (byte(b, start), byte(b, end)) {
        match int_step {
            Some(step) => return range_bytes(b, x, y, step, line),
            None if x.is_ascii_digit() && y.is_ascii_digit() => {}
            None => {
                return Err(Refusal::at(
                    "range() of characters by a step that is not whole, which PHP warns about",
                    line,
                ));
            }
        }
    }
    let bound = |b: &Blocks, v: Value, n: usize| -> Result<End, Refusal> {
        Ok(match v {
            Value::Bool(x) => End::Int(x as i64),
            Value::Int(i) => End::Int(i),
            Value::Float(x) => End::Float(x),
            Value::Str(s) => match numeric(b.bytes(s)) {
                Numeric::Int(i) => End::Int(i),
                Numeric::Float(x) => End::Float(x),
                _ => {
                    return Err(Refusal::at(
                        format!(
                            "range() given as argument #{n} a string that is no number, beside a bound that is no single byte, which PHP warns about"
                        ),
                        line,
                    ));
                }
            },
            _ => {
                return Err(Refusal::at(
                    "range() given a bound that is no number or string",
                    line,
                ));
            }
        })
    };
    let (start, end) = (bound(b, start, 1)?, bound(b, end, 2)?);
    for (x, n, which) in [(start, 1, "start"), (end, 2, "end")] {
        if let End::Float(x) = x
            && !x.is_finite()
        {
            return Err(range_error(
                format!(
                    "range(): Argument #{n} (${which}) must be a finite number, {} provided",
                    not_finite(x)
                ),
                line,
            ));
        }
    }
    match (start, end, int_step) {
        (End::Int(s), End::Int(e), Some(step)) => range_ints(b, s, e, step, line),
        _ => {
            let f = |x: End| match x {
                End::Int(i) => i as f64,
                End::Float(x) => x,
            };
            let step = match step {
                End::Int(i) => i as f64,
                End::Float(x) => x,
            };
            range_floats(b, f(start), f(end), step, line)
        }
    }
}

const INCREASING: &str =
    "range(): Argument #3 ($step) must be greater than 0 for increasing ranges";
const SPANNED: &str = "range(): Argument #3 ($step) must be less than the range spanned by argument #1 ($start) and argument #2 ($end)";

fn range_bytes(b: &mut Blocks, x: u8, y: u8, step: i64, line: u32) -> Result<Value, Refusal> {
    let up = x < y;
    if x != y && up && step < 0 {
        return Err(range_error(INCREASING, line));
    }
    let step = step.unsigned_abs();
    let span = (x as i64 - y as i64).unsigned_abs();
    if x != y && step > span {
        return Err(range_error(SPANNED, line));
    }
    let a = b.new_array(b.current_block());
    if x == y {
        b.push(
            a,
            Value::Str(Str::Page(&BYTES[x as usize..x as usize + 1])),
            line,
        )?;
        return Ok(Value::Array(a));
    }
    for i in 0..=span / step {
        let c = match up {
            true => x as u64 + i * step,
            false => x as u64 - i * step,
        } as usize;
        b.push(a, Value::Str(Str::Page(&BYTES[c..c + 1])), line)?;
    }
    Ok(Value::Array(a))
}

fn range_ints(b: &mut Blocks, s: i64, e: i64, step: i64, line: u32) -> Result<Value, Refusal> {
    if s == e {
        let a = b.new_array(b.current_block());
        b.push(a, Value::Int(s), line)?;
        return Ok(Value::Array(a));
    }
    let up = s < e;
    if up && step < 0 {
        return Err(range_error(INCREASING, line));
    }
    let step = step.unsigned_abs();
    let (lo, hi) = if up { (s, e) } else { (e, s) };
    let span = (hi as i128 - lo as i128) as u64;
    if step > span {
        return Err(range_error(SPANNED, line));
    }
    let calc = span / step;
    if calc.saturating_add(1) >= PHP_RANGES {
        let by = calc.wrapping_add(1).wrapping_sub(PHP_RANGES);
        return Err(range_error(
            format!(
                "The supplied range exceeds the maximum array size by {by} elements: start={lo}, end={hi}, step={step}. Calculated size: {calc}. Maximum size: {PHP_RANGES}."
            ),
            line,
        ));
    }
    b.array_fits(calc + 1, line)?;
    let a = b.new_array(b.current_block());
    for i in 0..=calc {
        let d = i as i128 * step as i128;
        let v = match up {
            true => s as i128 + d,
            false => s as i128 - d,
        };
        b.push(a, Value::Int(v as i64), line)?;
    }
    Ok(Value::Array(a))
}

fn range_floats(b: &mut Blocks, s: f64, e: f64, step: f64, line: u32) -> Result<Value, Refusal> {
    if s == e {
        let a = b.new_array(b.current_block());
        b.push(a, Value::Float(s), line)?;
        return Ok(Value::Array(a));
    }
    let up = s < e;
    if up && step < 0.0 {
        return Err(range_error(INCREASING, line));
    }
    let step = step.abs();
    let (lo, hi) = if up { (s, e) } else { (e, s) };
    if step > hi - lo {
        return Err(range_error(SPANNED, line));
    }
    // How many PHP makes room for: the steps the span holds, one more, rounded half up.
    let size = (hi - lo) / step + 1.0;
    let most = PHP_RANGES as f64;
    if size >= most {
        // To one place, a zero written without its sign.
        let one = |x: f64| match x == 0.0 {
            true => "0.0".to_string(),
            false => format!("{x:.1}"),
        };
        return Err(range_error(
            format!(
                "The supplied range exceeds the maximum array size by {} elements: start={}, end={}, step={}. Max size: {PHP_RANGES}",
                one(size - most),
                one(lo),
                one(hi),
                one(step)
            ),
            line,
        ));
    }
    let size = crate::number::round(size, 0, Mode::Up).unwrap_or(size) as u64;
    b.array_fits(size, line)?;
    // As many as there is room for, each the start plus a multiple of the step, up to the first
    // that is past the end; the first is the start itself, a zero with its sign.
    let a = b.new_array(b.current_block());
    b.push(a, Value::Float(s), line)?;
    for i in 1..size {
        let x = match up {
            true => s + i as f64 * step,
            false => s - i as f64 * step,
        };
        if (up && x > e) || (!up && x < e) {
            break;
        }
        b.push(a, Value::Float(x), line)?;
    }
    Ok(Value::Array(a))
}

// ---------------------------------------------------------------------------------------------
// The order `<=>` gives

/// How deep `orders` reads arrays and objects inside one another before it leaves the order to
/// PHP's algorithm.
const ORDERED_DEPTH: usize = 64;

/// Whether `<=>` puts `things` in one order whatever order they come in, so that a stable sort by
/// it gives PHP's answer: scalars all of one kind (`one_kind`); objects all of one class, none an
/// enum's case, of a plugin's class or with a declared property unset, those with as many
/// properties naming them in the same order, the values at each place in their turn ordered so;
/// or arrays, those of one length holding the same keys in the same order, the values under each
/// key ordered so.
pub(super) fn orders(b: &Blocks, things: &[Value], by_key: bool) -> bool {
    ordered(b, things, by_key, 0)
}

fn ordered(b: &Blocks, things: &[Value], by_key: bool, depth: usize) -> bool {
    if depth > ORDERED_DEPTH {
        return false;
    }
    let objects = things.iter().all(|v| matches!(v, Value::Object(_)));
    let arrays = things.iter().all(|v| matches!(v, Value::Array(_)));
    if !(objects || arrays) || things.is_empty() {
        return one_kind(b, things, by_key);
    }
    let mut groups: HashMap<usize, (Vec<Owned>, Vec<Vec<Value>>)> = HashMap::new();
    let mut class: Option<&[u8]> = None;
    for &v in things {
        let entries: Vec<(Key, Value)> = match v {
            Value::Object(o) => {
                let c = b.class_of(o);
                if c.kin.kind == ClassKind::Enum || b.has_state(o) || b.declared_unset(o) {
                    return false;
                }
                if *class.get_or_insert(&c.key[..]) != &c.key[..] {
                    return false;
                }
                b.object_props(o)
                    .into_iter()
                    .map(|(k, s)| (k, b.deref(s)))
                    .collect()
            }
            Value::Array(a) => b.entries(a),
            _ => unreachable!("all of one kind"),
        };
        // An object's properties go by their names, an int one's as its digits.
        let names: Vec<Owned> = entries
            .iter()
            .map(|&(k, _)| match (k, objects) {
                (Key::Int(i), true) => Owned::Str(Text::of_int(i).bytes().to_vec()),
                (k, _) => owned(b, k),
            })
            .collect();
        let (shape, columns) = groups
            .entry(entries.len())
            .or_insert_with(|| (names.clone(), vec![Vec::new(); entries.len()]));
        if *shape != names {
            return false;
        }
        for (column, (_, v)) in columns.iter_mut().zip(entries) {
            column.push(v);
        }
    }
    groups.values().all(|(_, columns)| {
        columns
            .iter()
            .all(|column| column.len() < 2 || ordered(b, column, false, depth + 1))
    })
}
