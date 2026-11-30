<?php
// query(): its statements, a fetch mode given with it, and statements with nothing.
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
$p = new PDO($dsn);
$p->exec("create temp table t (id serial primary key, s text); insert into t (s) values ('one'), ('two'), ('three')");
try { $s = $p->prepare("select 1; select 2"); $s->execute(); var_dump($s->fetchAll()); } catch (PDOException $e) { echo $e->getMessage(), "\n"; }
var_dump($p->query('select id, s from t order by id', PDO::FETCH_NUM)->fetch());
var_dump($p->query('select id, s from t order by id', PDO::FETCH_ASSOC)->fetchAll());
var_dump($p->query('select id, s from t order by id', PDO::FETCH_COLUMN, 1)->fetchAll());
class Named { public $id; public $s; }
var_dump($p->query('select id, s from t order by id limit 1', PDO::FETCH_CLASS, 'Named')->fetch());
var_dump($p->query('select id from t order by id', PDO::FETCH_OBJ)->fetch());
try { $s = $p->prepare('  ;'); var_dump($s->execute()); } catch (PDOException $e) { echo $e->getMessage(), "\n"; }
try { $s = $p->prepare('/* nothing */'); var_dump($s->execute()); } catch (PDOException $e) { echo $e->getMessage(), "\n"; }
foreach ([999, -1] as $mode) {
    try { $p->query('select 1', $mode); } catch (ValueError $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
}
try { $p->query(''); } catch (ValueError $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
$s = $p->query('select s from t order by id desc');
var_dump($s->queryString, $s->columnCount(), $s->rowCount(), $s->fetchColumn(), $s->fetchColumn());
var_dump($p->query("update t set s = upper(s)")->rowCount());
var_dump($p->query("select * from t")->rowCount());
