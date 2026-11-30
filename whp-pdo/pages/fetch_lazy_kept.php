<?php
// A PDORow kept: each fetch in PDO::FETCH_LAZY gives the same object while it lives, which holds
// its statement and reads the row the statement stands on now, whatever mode fetched it, all
// null past the last row and once closeCursor() has reset it; a statement run again stands on
// its first row. The statement does not hold its PDORow: one let go is gone, and the next fetch
// makes another. The mode reaches fetch() by setFetchMode(), query(), the connection's default
// and foreach, its flags of no account, never fetchAll(); the attributes are read as each member
// is, the columns' names as the statement last ran, a bound column written as the fetch runs.
$p = new PDO('sqlite::memory:');
$p->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_EXCEPTION);
$p->exec("create table t (id integer, name text)");
$p->exec("insert into t values (1, 'one'), (2, 'two'), (3, 'three')");
function d($label, ...$v) { echo "-- $label\n"; foreach ($v as $x) var_dump($x); }
function e($label, Throwable $t) { echo "-- $label\n", get_class($t), ': ', $t->getMessage(), "\n"; }
$s = $p->query("select id, name from t order by id");
$o = new stdClass;
d('the ids of the statement and of an object made before the row', spl_object_id($s), spl_object_id($o));
$r = $s->fetch(PDO::FETCH_LAZY);
d('the first row', spl_object_id($r), $r->id);
$r2 = $s->fetch(PDO::FETCH_LAZY);
d('the same object, on the second row', $r2 === $r, $r->id, $r->name);
$a = $s->fetch(PDO::FETCH_ASSOC);
d('fetched in another mode, it reads the newest row', $a, $r->id, $r['name']);
d('past the last', $s->fetch(PDO::FETCH_LAZY), $r->id, isset($r->id), isset($r[0]), empty($r[0]));
var_dump($r);
print_r($r);
echo "\n";
$s->closeCursor();
d('closeCursor', $r->name);
echo "-- run again\n";
$q = $p->prepare("select id, name from t where id >= ? order by id");
$q->execute([1]);
$k = $q->fetch(PDO::FETCH_LAZY);
d('the first run', $k->id);
$q->execute([2]);
d('run again: its first row, before a fetch', $k->id);
d('then fetched: the same object, the same row', $q->fetch(PDO::FETCH_LAZY) === $k, $k->id);
$q->execute([9]);
d('a run with no rows', $k->id, $k);
$q->execute([3]);
d('fetchColumn', $q->fetchColumn(1), $k->name);
$q->execute([1]);
$q->fetchAll();
d('fetchAll', $k->id);
$q->execute([2]);
$q->fetchObject();
d('fetchObject', $k->id);
echo "-- what holds what\n";
$s2 = $p->query("select id from t order by id");
$kept = $s2->fetch(PDO::FETCH_LAZY);
d('the statement and its row', spl_object_id($s2), spl_object_id($kept));
unset($s2);
$x = new stdClass;
d('the statement let go: the row holds it', $kept->id, $kept->queryString, spl_object_id($x));
unset($kept);
$y = new stdClass;
d('the row let go: both gone, the row last', spl_object_id($y));
unset($x, $y);
$s3 = $p->query("select id from t order by id");
$s3->fetch(PDO::FETCH_LAZY);
$z = new stdClass;
d('a row no one holds goes at once', spl_object_id($s3), spl_object_id($z));
$again = $s3->fetch(PDO::FETCH_LAZY);
d('the next fetch makes another', spl_object_id($again), $again->id);
unset($z, $again, $s3);
echo "-- foreach\n";
$s4 = $p->query("select id, name from t order by id");
$s4->setFetchMode(PDO::FETCH_LAZY);
$before = new stdClass;
d('before', spl_object_id($before));
$rows = [];
foreach ($s4 as $i => $row) {
    $made = new stdClass;
    d("step $i", spl_object_id($row), spl_object_id($made), $row->name);
    $rows[] = $row;
    unset($made);
}
d('every step the same object, past the last', $rows[0] === $rows[2], $rows[0]->name);
unset($rows, $row);
$after = new stdClass;
d('after', spl_object_id($after));
echo "-- the mode by other ways\n";
$s5 = $p->query("select id from t order by id", PDO::FETCH_LAZY);
foreach ($s5 as $row) {
    var_dump(get_class($row), $row->id);
}
$s6 = $p->query("select id from t order by id");
$s6->setFetchMode(PDO::FETCH_LAZY);
d('setFetchMode, then fetch()', get_class($s6->fetch()));
try { $s6->fetchAll(); } catch (ValueError $t) { e('then fetchAll()', $t); }
try { $p->query("select 1")->fetchAll(PDO::FETCH_LAZY); } catch (ValueError $t) { e('fetchAll(PDO::FETCH_LAZY)', $t); }
try { $p->query("select 1")->fetchAll(PDO::FETCH_LAZY | PDO::FETCH_GROUP); } catch (ValueError $t) {
    e('fetchAll(PDO::FETCH_LAZY | PDO::FETCH_GROUP)', $t);
}
foreach (['GROUP' => PDO::FETCH_GROUP, 'UNIQUE' => PDO::FETCH_UNIQUE] as $n => $f) {
    $s7 = $p->query("select id from t order by id");
    d("fetch(PDO::FETCH_LAZY | PDO::FETCH_$n)", get_class($s7->fetch(PDO::FETCH_LAZY | $f)));
    $s7 = $p->query("select id from t order by id");
    $s7->setFetchMode(PDO::FETCH_LAZY | $f);
    d("setFetchMode(PDO::FETCH_LAZY | PDO::FETCH_$n), fetch()", $s7->fetch()->id);
}
foreach (['CLASSTYPE' => PDO::FETCH_CLASSTYPE, 'PROPS_LATE' => PDO::FETCH_PROPS_LATE] as $n => $f) {
    try { $p->query("select 1")->fetch(PDO::FETCH_LAZY | $f); } catch (ValueError $t) { e("fetch(PDO::FETCH_LAZY | PDO::FETCH_$n)", $t); }
    try { $p->query("select 1")->setFetchMode(PDO::FETCH_LAZY | $f); } catch (ValueError $t) { e("setFetchMode(PDO::FETCH_LAZY | PDO::FETCH_$n)", $t); }
}
try { $p->query("select 1")->setFetchMode(PDO::FETCH_LAZY, 1); } catch (ArgumentCountError $t) { e('setFetchMode with an argument more', $t); }
d('an empty result', $p->query("select 1 where 0")->fetch(PDO::FETCH_LAZY));
$p->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, PDO::FETCH_LAZY);
d('the default mode', $p->getAttribute(PDO::ATTR_DEFAULT_FETCH_MODE), get_class($p->query("select 1 as a")->fetch()));
try { $p->query("select 1 as a")->fetchAll(); } catch (ValueError $t) { e('the default, fetchAll()', $t); }
foreach ($p->query("select 2 as a") as $row) {
    d('the default, foreach', get_class($row), $row->a);
}
$p->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, PDO::FETCH_BOTH);
echo "-- the attributes, as each member is read\n";
$s8 = $p->query("select null as a, '' as b, 1 as c, 1.5 as d");
$r8 = $s8->fetch(PDO::FETCH_LAZY);
$p->setAttribute(PDO::ATTR_ORACLE_NULLS, PDO::NULL_TO_STRING);
$p->setAttribute(PDO::ATTR_STRINGIFY_FETCHES, true);
var_dump($r8, isset($r8->a), $r8[0]);
$p->setAttribute(PDO::ATTR_ORACLE_NULLS, PDO::NULL_EMPTY_STRING);
var_dump($r8->b, isset($r8['b']), $r8);
$p->setAttribute(PDO::ATTR_ORACLE_NULLS, PDO::NULL_NATURAL);
$p->setAttribute(PDO::ATTR_STRINGIFY_FETCHES, false);
var_dump($r8->c, $r8->d);
$p->setAttribute(PDO::ATTR_CASE, PDO::CASE_UPPER);
$s9 = $p->query("select 1 as Ab, 2 as cd");
$r9 = $s9->fetch(PDO::FETCH_LAZY);
var_dump($r9, $r9->Ab, $r9->AB, $r9['CD']);
$p->setAttribute(PDO::ATTR_CASE, PDO::CASE_NATURAL);
echo "-- columns of odd names\n";
$s10 = $p->query("select 1 as a, 2 as a, 3 as queryString, 4 as \"5\", 5 as \"0\", 6 as \"\", 7 as \"A\"");
$r10 = $s10->fetch(PDO::FETCH_LAZY);
var_dump($r10);
print_r($r10);
echo "\n";
d('read', $r10->a, $r10['a'], $r10->queryString, $r10['queryString'], isset($r10->queryString),
    $r10['5'], $r10[5], $r10->{'5'}, $r10['0'], $r10[0], $r10->{''}, $r10[''], $r10->A);
echo "-- a bound column\n";
$s11 = $p->query("select 1 as a, 'z' as b");
$s11->bindColumn(1, $bx);
$s11->bindColumn('b', $by);
$r11 = $s11->fetch(PDO::FETCH_LAZY);
d('written', $bx, $by, $r11->a);
echo "-- a failed step\n";
$s12 = $p->query("select 1 as a union all select abs(-9223372036854775807 - 1)");
$r12 = $s12->fetch(PDO::FETCH_LAZY);
d('the first row', $r12->a);
try { $s12->fetch(PDO::FETCH_LAZY); } catch (PDOException $t) { e('the next', $t); }
d('then', $r12->a, $r12);
