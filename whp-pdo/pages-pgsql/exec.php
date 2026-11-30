<?php
// PDO::exec on PostgreSQL: the count of the statement it runs, none for a statement that gives rows.
$p = new PDO('pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo', 'kenny');
$runs = [
    'create temp table t (a int, b text)',
    "insert into t values (1, 'x'), (2, 'y'), (3, 'z')",
    "update t set b = 'q' where a > 1",
    'delete from t where a = 3',
    'delete from t where a > 100',
    'select 1 union select 2',
    'select a from t',
    "insert into t values (4, 'w') returning a",
    "update t set b = 'r' returning a",
    'show datestyle',
    'explain select 1',
    "  -- a comment\n select 1;  ",
    'select 1;;',
    'select count(*) from t',
    'create temp table u as select * from t',
    'alter table u add column c int',
    'drop table u',
    'truncate t',
    "insert into t select g, g::text from generate_series(1, 25) g",
];
foreach ($runs as $sql) {
    echo str_pad(json_encode($sql), 50), ' ';
    var_dump($p->exec($sql));
}
var_dump($p->query('select count(*), min(a), max(b) from t')->fetch(PDO::FETCH_NUM));
echo "done\n";
