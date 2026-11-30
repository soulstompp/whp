<?php
// exec(): what it returns, the server's row count for each statement, every statement of a string
// run, and lastInsertId().
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
$p = new PDO($dsn);
try { var_dump($p->lastInsertId()); } catch (PDOException $e) { echo $e->getMessage(), "\n"; }
var_dump($p->exec('create temp table t (id serial primary key, v text)'));
var_dump($p->exec("insert into t (v) values ('a'), ('b'), ('c')"));
var_dump($p->lastInsertId());
try { var_dump($p->lastInsertId('t')); } catch (PDOException $e) { echo $e->getMessage(), "\n"; }
var_dump($p->lastInsertId('t_id_seq'));
var_dump($p->exec("update t set v = 'z'"));
var_dump($p->exec('select 1'));
var_dump($p->exec('create temp table u (a int)'));
var_dump($p->exec("insert into u values (1); insert into u values (2)"));
var_dump($p->query('select count(*) from u')->fetchColumn());
var_dump($p->exec('delete from t where id > 1'));
var_dump($p->exec('BEGIN'), $p->exec('COMMIT'));
var_dump($p->lastInsertId());
var_dump($p->exec("insert into t (v) values ('d')"), $p->lastInsertId());
try { $p->exec(''); } catch (ValueError $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
var_dump($p->errorCode(), $p->errorInfo());
