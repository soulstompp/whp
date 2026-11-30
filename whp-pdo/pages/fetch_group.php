<?php
// PDO::FETCH_GROUP and PDO::FETCH_UNIQUE: fetchAll() keys each row by its first column, the rest
// of it in the mode given, gathered in lists under GROUP and the last row of each key under
// UNIQUE; with FETCH_COLUMN, the key and the value each from a column of its own; through
// setFetchMode(), query() and the connection's default; a fetch of one row passes them over.
$p = new PDO('sqlite::memory:');
$p->exec("create table t (id integer primary key, n int, s text, f real)");
$p->exec("insert into t values (1, 10, 'one', 1.5), (2, 20, 'two', null), (3, 20, 'three', 2.0)");
$p->exec("create table u (a, b, c, d)");
$p->exec("insert into u values (1, 'x', 10, 'p'), (2, 'y', 20, 'q'), (1, 'z', 30, 'r')");
function d($label, $v) { echo "-- $label\n"; var_dump($v); }
function e($label, Throwable $t) { echo "-- $label\n", get_class($t), ': ', $t->getMessage(), "\n"; }
foreach (['GROUP' => PDO::FETCH_GROUP, 'UNIQUE' => PDO::FETCH_UNIQUE, 'GROUP|UNIQUE' => PDO::FETCH_GROUP | PDO::FETCH_UNIQUE] as $fl => $flag) {
    foreach (['ASSOC', 'NUM', 'BOTH', 'OBJ', 'COLUMN', 'NAMED', 'DEFAULT'] as $m) {
        d("$fl|$m", $p->query('select n, s, id from t')->fetchAll($flag | constant("PDO::FETCH_$m")));
    }
    try { $p->query('select n, s, id from t')->fetchAll($flag | PDO::FETCH_KEY_PAIR); } catch (PDOException $t) { e("$fl|KEY_PAIR of three", $t); }
    d("$fl|KEY_PAIR of two", $p->query('select a, b from u')->fetchAll($flag | PDO::FETCH_KEY_PAIR));
    foreach ([0, 1, 2, 3] as $c) {
        d("$fl|COLUMN $c", $p->query('select * from u')->fetchAll($flag | PDO::FETCH_COLUMN, $c));
    }
    foreach ([4, -1] as $c) {
        try { $p->query('select * from u')->fetchAll($flag | PDO::FETCH_COLUMN, $c); } catch (Throwable $t) { e("$fl|COLUMN $c", $t); }
    }
    try { $p->query('select n from t')->fetchAll($flag | PDO::FETCH_COLUMN); } catch (Throwable $t) { e("$fl|COLUMN of one", $t); }
    d("$fl|COLUMN 0 of one", $p->query('select a from u')->fetchAll($flag | PDO::FETCH_COLUMN, 0));
    d("$fl|ASSOC of one", $p->query('select n from t')->fetchAll($flag | PDO::FETCH_ASSOC));
    d("$fl fetch", $p->query('select n, s, id from t')->fetch($flag | PDO::FETCH_ASSOC));
}
d('keys', $p->query("select null, 1 union all select 1.5, 2 union all select '07', 3 union all select '7', 4 union all select x'41', 5 union all select 2.0, 6 union all select 7, 7")->fetchAll(PDO::FETCH_GROUP | PDO::FETCH_COLUMN));
d('NAMED repeats', $p->query('select a, b as k, c as k from u')->fetchAll(PDO::FETCH_GROUP | PDO::FETCH_NAMED));
d('NAMED key repeated', $p->query('select a as k, b as k, c from u')->fetchAll(PDO::FETCH_GROUP | PDO::FETCH_NAMED));
d('BOTH key repeated', $p->query('select a as k, b as k from u')->fetchAll(PDO::FETCH_GROUP | PDO::FETCH_BOTH));
class Row { public $id; public $s; public $made = 'no';
    function __construct($a = 'none') { $this->made = "ctor($a) id=" . var_export($this->id, true); } }
d('GROUP|CLASS', $p->query('select s, id from t')->fetchAll(PDO::FETCH_GROUP | PDO::FETCH_CLASS, 'Row'));
d('UNIQUE|CLASS', $p->query('select n, id from t')->fetchAll(PDO::FETCH_UNIQUE | PDO::FETCH_CLASS, 'Row', ['u']));
d('UNIQUE|OBJ', $p->query('select n, id, s from t')->fetchAll(PDO::FETCH_UNIQUE | PDO::FETCH_OBJ));
$s = $p->query('select a, b from u');
d('setFetchMode', $s->setFetchMode(PDO::FETCH_GROUP | PDO::FETCH_ASSOC));
d('fetch in it', $s->fetch());
d('fetchAll in it', $s->fetchAll());
$s = $p->query('select a, b from u');
$s->setFetchMode(PDO::FETCH_UNIQUE | PDO::FETCH_COLUMN, 1);
d('fetch in UNIQUE|COLUMN 1', $s->fetch());
d('fetchAll in it', $s->fetchAll());
echo "-- walk in GROUP|NUM\n";
$s = $p->query('select a, b from u');
$s->setFetchMode(PDO::FETCH_GROUP | PDO::FETCH_NUM);
foreach ($s as $k => $r) { echo "$k => ", implode(',', $r), "\n"; }
d('query', $p->query('select a, b from u', PDO::FETCH_GROUP | PDO::FETCH_NUM)->fetchAll());
d('query COLUMN 1', $p->query('select a, b from u', PDO::FETCH_GROUP | PDO::FETCH_COLUMN, 1)->fetchAll());
$p->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, PDO::FETCH_GROUP | PDO::FETCH_NUM);
d('default', $p->query('select a, b from u')->fetchAll());
d('default, one row', $p->query('select a, b from u')->fetch());
$p->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, PDO::FETCH_GROUP | PDO::FETCH_COLUMN);
d('default GROUP|COLUMN', $p->query('select a, b from u')->fetchAll());
$p->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, PDO::FETCH_UNIQUE);
try { $p->query('select a, b from u')->fetchAll(); } catch (Throwable $t) { e('default UNIQUE alone', $t); }
try { $p->query('select a, b from u')->fetch(); } catch (Throwable $t) { e('default UNIQUE alone, one row', $t); }
$p->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, PDO::FETCH_BOTH);
$s = $p->query('select a, c from u');
$s->fetch();
d('after one fetch', $s->fetchAll(PDO::FETCH_GROUP | PDO::FETCH_COLUMN));
