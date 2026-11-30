<?php
// getColumnMeta(): what SQLite tells of each column, its declared type and its table where it
// comes from one, and the type of the value of the row the engine stands on: before the
// statement runs, as it runs, row by row, past its last row, and once its cursor is closed.
$p = new PDO('sqlite::memory:');
$p->exec('create table t (a integer primary key, b text not null, c real, d blob, e varchar(10), f, g numeric, h boolean, i datetime, j Integer)');
$p->exec("insert into t values (1, 'x', 1.5, x'00ff', 'e', 5, 3, 1, '2020', 7), (2, 'y', null, null, null, null, null, null, null, null)");
$p->exec('create view v as select a, b || 1 as bb from t');
function show($label, Throwable $e) {
    echo $label, ': ', get_class($e), ' [', var_export($e->getCode(), true), '] ', $e->getMessage(), "\n";
}
function brief($m) {
    return $m === false ? 'false' : $m['name'] . ' ' . $m['native_type'] . ' ' . $m['pdo_type'] . ' ' . ($m['sqlite:decl_type'] ?? '-') . ' ' . ($m['table'] ?? '-') . ' ' . implode(',', $m['flags']);
}
$s = $p->prepare('select a, b, c, d, e, f, g, h, i, j, a + 1 as calc, 1 as one, \'s\' as lit, null as n, 2.5 as r, t.b as tb from t');
var_dump($s->getColumnMeta(0));
$s->execute();
var_dump($s->getColumnMeta(0), $s->getColumnMeta(3), $s->getColumnMeta(5), $s->getColumnMeta(10));
try { $s->getColumnMeta(-1); } catch (ValueError $e) { show('column -1', $e); }
for ($round = 0; $round < 4; $round++) {
    echo "after $round fetches\n";
    for ($i = 0; $i < 16; $i++) {
        echo '  ', brief($s->getColumnMeta($i)), "\n";
    }
    $s->fetch();
}
$s->closeCursor();
var_dump($s->getColumnMeta(0));
$s = $p->query('select * from v');
echo brief($s->getColumnMeta(0)), "\n", brief($s->getColumnMeta(1)), "\n";
$s = $p->query('select x.a from (select a from t) x');
echo brief($s->getColumnMeta(0)), "\n";
$s = $p->query('with w as (select b from t) select b from w');
echo brief($s->getColumnMeta(0)), "\n";
$s = $p->query('select count(*) from t');
var_dump($s->getColumnMeta(0));
$s = $p->query('select a from t where 0');
var_dump($s->getColumnMeta(0));
$s = $p->prepare('insert into t (a, b) values (3, 3)');
$s->execute();
var_dump($s->getColumnMeta(0));
$p->setAttribute(PDO::ATTR_CASE, PDO::CASE_UPPER);
$s = $p->query('select a, b as Bee from t');
echo brief($s->getColumnMeta(0)), "\n", brief($s->getColumnMeta(1)), "\n";
