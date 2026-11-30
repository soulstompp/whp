<?php
// PDO::FETCH_NAMED: each column by its name, a name the result repeats gathering its values in a
// list, through fetch(), fetchAll(), setFetchMode(), query() and a walk, with ATTR_CASE, and
// as the connection's default.
$p = new PDO('sqlite::memory:');
$p->exec("create table t (id integer primary key, n int, s text)");
$p->exec("insert into t values (1, 10, 'one'), (2, 20, 'two'), (3, 20, 'three')");
function d($label, $v) { echo "-- $label\n"; var_dump($v); }
function e($label, Throwable $t) { echo "-- $label\n", get_class($t), ': ', $t->getMessage(), "\n"; }
d('fetch', $p->query('select id as a, s as a, n as a, id as b from t limit 1')->fetch(PDO::FETCH_NAMED));
d('no repeats', $p->query('select id, n, s from t limit 1')->fetch(PDO::FETCH_NAMED));
d('fetchAll', $p->query('select id as a, s as a from t')->fetchAll(PDO::FETCH_NAMED));
$p->setAttribute(PDO::ATTR_CASE, PDO::CASE_LOWER);
d('folded to one name', $p->query('select id as A, s as a from t limit 1')->fetch(PDO::FETCH_NAMED));
$p->setAttribute(PDO::ATTR_CASE, PDO::CASE_NATURAL);
try { $p->query('select 1')->fetchAll(PDO::FETCH_NAMED, 1); } catch (Throwable $t) { e('fetchAll with an argument', $t); }
try { $p->query('select 1')->setFetchMode(PDO::FETCH_NAMED, 1); } catch (Throwable $t) { e('setFetchMode with an argument', $t); }
$s = $p->query('select id as a, s as a from t');
d('setFetchMode', $s->setFetchMode(PDO::FETCH_NAMED));
d('fetch in it', $s->fetch());
d('fetchAll in it', $s->fetchAll());
echo "-- walk\n";
foreach ($p->query('select id as a, s as a from t', PDO::FETCH_NAMED) as $k => $r) { echo "$k => "; var_dump($r); }
d('default', $p->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, PDO::FETCH_NAMED));
d('fetch by default', $p->query('select id as a, s as a from t')->fetch());
d('fetchAll by default', $p->query('select n as k, s as k from t')->fetchAll());
$p->setAttribute(PDO::ATTR_STRINGIFY_FETCHES, true);
d('stringified', $p->query('select id as a, n as a from t limit 1')->fetch());
