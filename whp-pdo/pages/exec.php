<?php
// exec(): what it returns, the engine's change counter carried from one statement to the next,
// every statement of a string run, and lastInsertId().
$p = new PDO('sqlite::memory:');
var_dump($p->lastInsertId());
var_dump($p->exec('create table t (id integer primary key, v)'));
var_dump($p->exec("insert into t (v) values ('a'), ('b'), ('c')"));
var_dump($p->lastInsertId(), $p->lastInsertId('t'));
var_dump($p->exec("update t set v = 'z'"));
var_dump($p->exec('select 1'));
var_dump($p->exec('create table u (a)'));
var_dump($p->exec("insert into u values (1); insert into u values (2)"));
var_dump($p->query('select count(*) from u')->fetchColumn());
var_dump($p->exec('delete from t where id > 1'));
var_dump($p->exec('BEGIN'), $p->exec('COMMIT'));
var_dump($p->lastInsertId());
var_dump($p->exec("insert into t (v) values ('d')"), $p->lastInsertId());
try { $p->exec(''); } catch (ValueError $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
var_dump($p->errorCode(), $p->errorInfo());
