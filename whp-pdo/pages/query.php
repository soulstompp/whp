<?php
// query(): its first statement only, a fetch mode given with it, and statements with nothing.
$p = new PDO('sqlite::memory:');
$p->exec("create table t (id integer primary key, s text); insert into t (s) values ('one'), ('two'), ('three')");
var_dump($p->query("select 1; select 2")->fetchAll());
var_dump($p->query('select id, s from t', PDO::FETCH_NUM)->fetch());
var_dump($p->query('select id, s from t', PDO::FETCH_ASSOC)->fetchAll());
var_dump($p->query('select id, s from t', PDO::FETCH_COLUMN, 1)->fetchAll());
class Named { public $id; public $s; }
var_dump($p->query('select id, s from t limit 1', PDO::FETCH_CLASS, 'Named')->fetch());
var_dump($p->query('select id from t', PDO::FETCH_OBJ)->fetch());
var_dump($p->query('  ;'));
var_dump($p->query('/* nothing */'));
foreach ([999, -1] as $mode) {
    try { $p->query('select 1', $mode); } catch (ValueError $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
}
try { $p->query(''); } catch (ValueError $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
$s = $p->query('select s from t order by id desc');
var_dump($s->queryString, $s->columnCount(), $s->rowCount(), $s->fetchColumn(), $s->fetchColumn());
var_dump($p->query("update t set s = upper(s)")->rowCount());
var_dump($p->query("select * from t")->rowCount());
