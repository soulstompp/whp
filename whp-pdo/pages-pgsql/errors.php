<?php
// The error modes PDO's core runs, exception and silent, on the connection and on a statement;
// PDOException's message, code and errorInfo; errorCode() and errorInfo().
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
$p = new PDO($dsn);
var_dump($p->getAttribute(PDO::ATTR_ERRMODE));
var_dump($p->errorCode(), $p->errorInfo());
try { $s = $p->prepare('select * from missing'); $s->execute(); } catch (PDOException $e) {
    echo get_class($e), "\n";
    var_dump($e->getMessage(), $e->getCode(), $e->errorInfo, $e->getLine(), $e->getPrevious());
    var_dump($e instanceof RuntimeException, $e instanceof Exception);
}
var_dump($p->errorCode(), $p->errorInfo());
try { $p->exec('create temp table t (a int primary key)'); $p->exec('insert into t values (1)'); $p->exec('insert into t values (1)'); }
catch (PDOException $e) { var_dump($e->getMessage(), $e->getCode(), $e->errorInfo); }
try { $p->prepare('select nope('); echo "prepare returned\n"; } catch (PDOException $e) { var_dump($e->getMessage()); }
$s = $p->prepare('insert into t values (?)');
try { $s->execute([1]); } catch (PDOException $e) { var_dump($e->getMessage(), $s->errorCode(), $s->errorInfo(), $p->errorCode()); }
try { $p->exec("create temp table m (a integer primary key); insert into m values ('x')"); } catch (PDOException $e) { var_dump($e->getMessage(), $e->errorInfo); }
try { $p->exec('nope'); } catch (PDOException $e) { var_dump($e->getMessage()); }
try { $s = $p->prepare('select 9223372036854775807 + 1'); $s->execute(); } catch (PDOException $e) { var_dump($e->getMessage()); }
echo "== silent\n";
$p->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_SILENT);
$s = $p->prepare('select * from missing');
var_dump($s->execute(), $s->errorCode(), $s->errorInfo(), $p->errorCode(), $p->errorInfo());
var_dump($p->query('select 1'), $p->errorCode(), $p->errorInfo());
var_dump($p->exec('nope'), $p->errorCode(), $p->errorInfo());
var_dump($p->prepare('select nope('), $p->errorCode());
$s = $p->prepare('insert into t values (?)');
var_dump($s->execute([1]), $s->errorCode(), $s->errorInfo(), $p->errorCode());
var_dump($s->execute([2]), $s->errorCode(), $s->errorInfo());
echo "== attribute values\n";
foreach ([[PDO::ATTR_ERRMODE, 7], [PDO::ATTR_ERRMODE, 'x'], [PDO::ATTR_CASE, 9], [9999, 1], [PDO::ATTR_DEFAULT_FETCH_MODE, 999]] as [$a, $v]) {
    try { var_dump($p->setAttribute($a, $v)); } catch (Throwable $t) { echo get_class($t), ': ', $t->getMessage(), "\n"; }
}
$p->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, PDO::FETCH_BOTH);
$p->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_EXCEPTION);
foreach ([[9999, 1], [PDO::ATTR_AUTOCOMMIT, 0], [PDO::ATTR_PREFETCH, 0], [PDO::ATTR_EMULATE_PREPARES, true]] as [$a, $v]) {
    try { var_dump($p->setAttribute($a, $v)); } catch (Throwable $t) { echo get_class($t), ': ', $t->getMessage(), "\n"; }
}
try { var_dump($p->getAttribute(PDO::ATTR_AUTOCOMMIT)); } catch (PDOException $e) { var_dump($e->getMessage(), $e->getCode(), $e->errorInfo); }
var_dump($p->errorCode(), $p->errorInfo());
