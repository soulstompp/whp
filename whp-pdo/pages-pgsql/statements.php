<?php
// query, prepare and execute on PostgreSQL: their counts, their columns, a statement run again, and
// the values execute() is given for parameters the page wrote as $1.
$p = new PDO('pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo', 'kenny');
$p->exec('create temp table t (a int, b text)');
$q = $p->query("insert into t values (1, 'x'), (2, 'y'), (3, 'z')");
var_dump($q->rowCount(), $q->columnCount(), $q->fetch(), $q->fetchAll());
$q = $p->query('select a, b from t order by a');
var_dump($q->rowCount(), $q->columnCount(), $q->fetchAll(PDO::FETCH_NUM));
$q = $p->query("update t set b = 'u' where a < 3");
var_dump($q->rowCount(), $q->fetchAll(PDO::FETCH_NUM), $q->fetch());
var_dump($p->query('create temp table w (a int)')->fetchAll());
var_dump($p->query("update t set b = 'v' where a = 1 returning a, b")->rowCount());
var_dump($p->query('delete from t where a > 100')->rowCount());
var_dump($p->query('show datestyle')->rowCount(), $p->query('values (1), (2), (3)')->rowCount());
var_dump($p->query('select 1;')->fetchAll(PDO::FETCH_ASSOC));
var_dump($p->query('select a from t order by a')->queryString);
$s = $p->prepare('select a, b from t where a >= 2 order by a');
var_dump($s->queryString, $s->columnCount(), $s->rowCount(), $s->fetch(), $s->fetchAll());
var_dump($s->execute(), $s->columnCount(), $s->rowCount(), $s->fetch(PDO::FETCH_ASSOC));
var_dump($s->fetchAll(PDO::FETCH_ASSOC), $s->fetch());
var_dump($s->execute(), $s->fetchAll(PDO::FETCH_COLUMN));
$p->exec("insert into t values (4, 'w')");
var_dump($s->execute(null), $s->fetchAll(PDO::FETCH_COLUMN), $s->rowCount());
$s = $p->prepare("insert into t values (5, 'v')");
var_dump($s->execute(), $s->rowCount(), $s->columnCount(), $s->fetchAll());
var_dump($s->execute([]), $s->rowCount());
// The values given for $1-style parameters reach the server as NULL.
$s = $p->prepare('select $1::int as v, $2::text as w, $1::int is null as gone');
var_dump($s->execute(['5', 'hello']), $s->fetchAll(PDO::FETCH_ASSOC));
$s = $p->prepare('select $1::text as v');
var_dump($s->execute(['x']), $s->fetch(PDO::FETCH_ASSOC));
var_dump($s->execute([null]), $s->fetch(PDO::FETCH_ASSOC));
var_dump($s->execute([1 => 'y']), $s->fetch(PDO::FETCH_ASSOC));
$s = $p->prepare('select count(*) from t where a = $1::int');
var_dump($s->execute([2]), $s->fetchColumn());
$s = $p->prepare('update t set b = $1::text where a = 1');
var_dump($s->execute(['z']), $s->rowCount());
var_dump($p->query('select a, b is null as cleared from t order by a')->fetchAll(PDO::FETCH_NUM));
echo "done\n";
