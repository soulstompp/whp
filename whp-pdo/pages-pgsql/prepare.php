<?php
// prepare() and execute(): PDO's ? and :name rewritten for the server, an array of values bound as
// text, too few and too many, and what a statement reports before and after it runs.
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
$p = new PDO($dsn);
$p->exec('create temp table t (id serial primary key, v text)');
function run($p, $sql, $values) {
    try {
        $s = $p->prepare($sql);
        var_dump($s->execute($values));
        return $s;
    } catch (Throwable $t) {
        echo get_class($t), ': ', $t->getMessage(), "\n";
    }
}
run($p, 'insert into t (v) values (?)', ['a']);
run($p, 'insert into t (v) values (:v)', [':v' => 'b']);
run($p, 'insert into t (v) values (:v)', ['v' => 'c']);
run($p, 'insert into t (v) values (:v || :v)', ['v' => 'd']);
run($p, 'insert into t (v) values (? || :v)', ['e', 'v' => 'f']);
run($p, 'insert into t (v) values (?)', []);
run($p, 'insert into t (v) values (?)', ['g', 'h']);
run($p, 'insert into t (v) values (:v)', ['w' => 'i']);
run($p, 'insert into t (v) values (?)', ['x' => 'j']);
run($p, 'insert into t (v) values (?)', [7]);
run($p, 'insert into t (v) values (?)', [7.25]);
run($p, 'insert into t (v) values (?)', [0.1 + 0.2]);
run($p, 'insert into t (v) values (? || ?)', [null, true]);
run($p, 'insert into t (v) values (?)', [false]);
run($p, 'insert into t (v) values (?)', [true]);
run($p, 'insert into t (v) values (?)', [null]);
run($p, 'insert into t (v) values (?)', null);
var_dump($p->query('select id, v, pg_typeof(v) from t order by id')->fetchAll(PDO::FETCH_NUM));
$s = run($p, "select '?', ':x', \"?\" ", []);
var_dump($s?->fetch(PDO::FETCH_NUM));
$s = run($p, "select '?', ':x', 1 as \"?\" ", []);
var_dump($s?->fetch(PDO::FETCH_NUM));
$s = run($p, "select 1 -- ? \n, 2 /* :x */", []);
var_dump($s?->fetch(PDO::FETCH_NUM));
$s = run($p, 'select ?1, ?1', [7]);
var_dump($s?->fetch(PDO::FETCH_NUM));
$s = run($p, 'select $1', ['5']);
var_dump($s?->fetch(PDO::FETCH_NUM));
$s = run($p, 'select $1, ?', ['5', '6']);
var_dump($s?->fetch(PDO::FETCH_NUM));
run($p, 'select @a', ['@a' => 5]);
$s = run($p, 'select ?, ?', [1 => 'b', 0 => 'a']);
var_dump($s?->fetch(PDO::FETCH_NUM));
try { $s = $p->prepare("select ?, 'a'::text"); $s->execute([1]); var_dump($s->fetch(PDO::FETCH_NUM)); } catch (PDOException $e) { echo $e->getMessage(), "\n"; }
try { $s = $p->prepare('select nope('); echo "prepared\n"; $s->execute(); } catch (PDOException $e) { echo $e->getMessage(), "\n"; }
try { $p->prepare(''); } catch (ValueError $e) { echo $e->getMessage(), "\n"; }
var_dump($p->prepare('  ;'));
$s = $p->prepare('select id, v from t where id < ? order by id');
var_dump($s->columnCount(), $s->rowCount(), $s->errorCode(), $s->errorInfo(), $s->fetch(), $s->fetchAll());
var_dump($s->execute([3]), $s->columnCount(), $s->rowCount(), $s->errorCode(), $s->errorInfo());
var_dump($s->fetch(PDO::FETCH_NUM));
var_dump($s->execute([2]), $s->fetchAll(PDO::FETCH_NUM));
$d = $p->prepare('delete from t where id > ?');
var_dump($d->execute([10]), $d->rowCount(), $d->columnCount());
try { $s->execute('x'); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
var_dump($s->closeCursor());
try { $s->nextRowset(); } catch (PDOException $e) { echo $e->getMessage(), "\n"; var_dump($e->errorInfo); }
var_dump($s->queryString);
