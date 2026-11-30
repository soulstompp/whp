<?php
// PDO::FETCH_LAZY: fetch() gives the statement's PDORow, which reads the row the statement stands
// on as each member is asked for: $row->name and $row['name'] by name, $row[0] and $row['0'] by
// place, `queryString` before any column; isset, empty and property_exists as PDO answers them,
// an int offset set wherever the result has a column there; the printers show queryString and
// each column, the walks and casts nothing; writes and unsets throw, and so do new and clone.
$p = new PDO('sqlite::memory:');
$p->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_EXCEPTION);
$p->exec("create table t (id integer, name text, n real)");
$p->exec("insert into t values (1, 'one', 1.5), (2, '0', null), (3, 'three', 3.0)");
function d($label, ...$v) { echo "-- $label\n"; foreach ($v as $x) var_dump($x); }
function e($label, Throwable $t) { echo "-- $label\n", get_class($t), ': ', $t->getMessage(), "\n"; }
$s = $p->query("select id, name, n from t order by id");
$r = $s->fetch(PDO::FETCH_LAZY);
var_dump($r);
d('its class', get_class($r), $r instanceof PDORow, $r instanceof stdClass, $r instanceof Traversable,
    $r instanceof ArrayAccess, $r instanceof Countable, get_parent_class($r), class_implements($r),
    get_class_methods($r), method_exists($r, '__get'), method_exists($r, 'offsetGet'),
    method_exists($r, '__construct'), is_object($r), is_iterable($r), is_countable($r), (bool) $r);
d('by name', $r->id, $r->name, $r->n, $r['id'], $r['name'], $r['n']);
d('by place', $r[0], $r[1], $r[2], $r['0'], $r['1'], $r->{'0'}, $r->{'2'});
d('whole numbers in strings', $r[' 1'], $r['1 '], $r['01'], $r['+1'], $r->{' 1'}, $r->{'01'});
d('other keys', $r[true], $r[false], $r[null], $r[1.0], $r[1.7], $r[-0.0], $r[INF], $r['1.5'],
    $r['1e0'], $r['0x1'], $r[''], $r[-1], $r[3], $r[PHP_INT_MAX], $r['9223372036854775808']);
d('no such column', $r->nope, $r['nope'], $r->ID, $r['ID'], $r->{''}, $r->{'-1'}, $r->{'1.5'});
d('queryString', $r->queryString, $r['queryString']);
d('??', $r->id ?? 'none', $r->nope ?? 'none', $r[0] ?? 'none', $r[9] ?? 'none', $r['name'] ?? 'none');
d('a string read through', $r->name[1], $r['name'][0], $r->name[9] ?? 'none', isset($r['name'][1]),
    isset($r->name[5]), $r->id->x ?? 'none', isset($r->id->x), isset($r['id']['x']));
echo "-- interpolated\n{$r->name} {$r['name']} $r[name]\n";
echo "-- list\n";
[$a, $b, $c] = $r;
var_dump($a, $b, $c);
['name' => $a, 'id' => $b] = $r;
var_dump($a, $b);
[, , $c] = $r;
var_dump($c);
foreach (['id', 'name', 'n', 'queryString', 'nope', '0', '2', ' 1', ''] as $k) {
    echo "-- $k: ", json_encode([isset($r->$k), empty($r->$k), property_exists($r, $k), isset($r[$k]),
        empty($r[$k])]), "\n";
}
foreach ([0, 1, 2, 3, -1, PHP_INT_MAX] as $k) {
    echo "-- [$k]: ", json_encode([isset($r[$k]), empty($r[$k])]), "\n";
}
echo "-- other keys set: ", json_encode([isset($r[true]), isset($r[1.0]), isset($r[false]), isset($r[null]),
    isset($r[0.0]), isset($r[1.5]), empty($r[true]), empty($r[null])]), "\n";
d('property_exists of the class', property_exists('PDORow', 'queryString'), property_exists('PDORow', 'id'));
echo "-- print_r\n";
print_r($r);
echo "\n", print_r([$r, 'k' => $r], true);
echo "-- var_export\n";
var_export($r);
echo "\n";
var_export([$r]);
echo "\n-- json_encode\n", json_encode($r), ' ', json_encode([$r, 'k' => $r]), "\n";
d('(array)', (array) $r);
d('get_object_vars', get_object_vars($r));
echo "-- foreach over it\n";
foreach ($r as $k => $v) {
    var_dump($k, $v);
}
d('array_column', array_column([['id' => 9]], 'id'));
d('compared', $r == $r, $r === $r, $r != $r, $r <=> $r, $r < $r, $r <= $r, $r == true, $r == false,
    $r == null, $r == 'x', $r == [], $r == 1, $r == new stdClass, $r <=> 1, 1 <=> $r, $r < 'x', 'x' < $r);
$s2 = $p->query("select id from t order by id desc");
$r2 = $s2->fetch(PDO::FETCH_LAZY);
d('two PDORows', $r == $r2, $r != $r2, $r < $r2, $r > $r2, $r <= $r2, $r >= $r2, $r <=> $r2, $r2 <=> $r,
    $r2->id, $r->id);
echo "-- writes\n";
try { $r->id = 5; } catch (Error $t) { e('$r->id = 5', $t); }
try { $r->zz = 5; } catch (Error $t) { e('$r->zz = 5', $t); }
try { $r['id'] = 5; } catch (Error $t) { e("\$r['id'] = 5", $t); }
try { $r[] = 5; } catch (Error $t) { e('$r[] = 5', $t); }
try { $r->queryString = 'x'; } catch (Error $t) { e('$r->queryString', $t); }
try { $r->id .= 'x'; } catch (Error $t) { e('$r->id .= x', $t); }
try { $r['id'] .= 'x'; } catch (Error $t) { e("\$r['id'] .= x", $t); }
try { $r->id += 1; } catch (Error $t) { e('$r->id += 1', $t); }
try { $r->name -= 1; } catch (Error $t) { e("\$r->name -= 1, a string that is no number", $t); }
try { $r->id++; } catch (Error $t) { e('$r->id++', $t); }
try { --$r->id; } catch (Error $t) { e('--$r->id', $t); }
try { $r->id ??= 9; d('$r->id ??= 9, set', $r->id); } catch (Error $t) { e('$r->id ??= 9', $t); }
try { $r['name'] ??= 9; d("\$r['name'] ??= 9, set", $r['name']); } catch (Error $t) { e("\$r['name'] ??= 9", $t); }
try { $r->nope ??= 9; } catch (Error $t) { e('$r->nope ??= 9', $t); }
try { $r['nope'] ??= 9; } catch (Error $t) { e("\$r['nope'] ??= 9", $t); }
try { unset($r->id); } catch (Error $t) { e('unset($r->id)', $t); }
try { unset($r->nope); } catch (Error $t) { e('unset($r->nope)', $t); }
try { unset($r['id']); } catch (Error $t) { e("unset(\$r['id'])", $t); }
try { unset($r[0]); } catch (Error $t) { e('unset($r[0])', $t); }
function made() { echo "(the value is made first) "; return 1; }
try { $r->id = made(); } catch (Error $t) { e('the value before the throw', $t); }
d('unchanged', $r->id, $r->name);
echo "-- what PHP throws for\n";
try { $c = clone $r; } catch (Error $t) { e('clone', $t); }
try { count($r); } catch (TypeError $t) { e('count', $t); }
try { echo $r; } catch (Error $t) { e('echo', $t); }
try { iterator_to_array($r); } catch (TypeError $t) { e('iterator_to_array', $t); }
try { $r->nothing(); } catch (Error $t) { e('a method', $t); }
$o = new stdClass;
try {
    new PDORow;
} catch (PDOException $t) {
    e('new PDORow', $t);
    d('its code, line, trace and errorInfo', $t->getCode(), $t->getLine(), $t->getTrace(), $t->errorInfo);
    d('the ids: the object made, then the throwable', spl_object_id($o), spl_object_id($t));
}
try { new PDORow(1, 2); } catch (PDOException $t) { e('new PDORow(1, 2)', $t); }
function inside() { return new PDORow(); }
try { inside(); } catch (PDOException $t) { e('new PDORow in a function', $t); d('its trace', count($t->getTrace())); }
$o2 = new stdClass;
d('the object new made has gone', spl_object_id($o2));
