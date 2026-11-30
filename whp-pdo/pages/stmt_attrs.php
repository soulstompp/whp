<?php
// PDOStatement::getAttribute() and setAttribute() as SQLite's driver answers them: the few it
// has, Pdo\Sqlite::ATTR_BUSY_STATEMENT as the statement runs and ends, the explain mode and what
// it takes, and every other attribute, which it does not support.
$p = new PDO('sqlite::memory:');
$p->exec('create table t (a integer)');
$p->exec('insert into t values (1), (2)');
function show($label, Throwable $e) {
    echo $label, ': ', get_class($e), ' [', var_export($e->getCode(), true), '] ', $e->getMessage(), "\n";
    if ($e instanceof PDOException) {
        echo '  ', implode(' | ', $e->errorInfo ?? []), "\n";
    }
}
$s = $p->prepare('select a from t');
foreach ([0, 1, 2, 3, 4, 5, 8, 11, 12, 13, 16, 17, 19, 20, 1000, 1002, 1003, 1004, 1005, 99] as $a) {
    try {
        echo "get $a: ";
        var_dump($s->getAttribute($a));
    } catch (PDOException $e) {
        show('', $e);
    }
    echo '  ', $s->errorCode(), "\n";
}
foreach ([[0, 1], [3, 0], [8, 1], [17, true], [19, 2], [1000, 1], [1001, 1], [1003, 1], [1004, 1], [1004, 2], [1004, 0], [99, 1]] as [$a, $v]) {
    echo "set $a: ";
    var_dump($s->setAttribute($a, $v));
}
try { $s->setAttribute(Pdo\Sqlite::ATTR_EXPLAIN_STATEMENT, 9); } catch (ValueError $e) { show('explain 9', $e); }
try { $s->setAttribute(Pdo\Sqlite::ATTR_EXPLAIN_STATEMENT, 'x'); } catch (TypeError $e) { show('explain x', $e); }
var_dump($s->getAttribute(Pdo\Sqlite::ATTR_EXPLAIN_STATEMENT));
$s = $p->prepare('select a from t');
var_dump($s->getAttribute(Pdo\Sqlite::ATTR_BUSY_STATEMENT));
$s->execute();
var_dump($s->getAttribute(Pdo\Sqlite::ATTR_BUSY_STATEMENT));
$s->fetch();
var_dump($s->getAttribute(Pdo\Sqlite::ATTR_BUSY_STATEMENT));
$s->fetch();
var_dump($s->getAttribute(Pdo\Sqlite::ATTR_BUSY_STATEMENT));
$s->fetch();
var_dump($s->getAttribute(Pdo\Sqlite::ATTR_BUSY_STATEMENT));
$s->execute();
var_dump($s->getAttribute(Pdo\Sqlite::ATTR_BUSY_STATEMENT));
$s->closeCursor();
var_dump($s->getAttribute(Pdo\Sqlite::ATTR_BUSY_STATEMENT));
$s->execute();
$s->fetchAll();
var_dump($s->getAttribute(Pdo\Sqlite::ATTR_BUSY_STATEMENT));
$s = $p->prepare('insert into t values (3)');
$s->execute();
var_dump($s->getAttribute(Pdo\Sqlite::ATTR_BUSY_STATEMENT));
$p->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_SILENT);
$s = $p->prepare('select a from t');
var_dump($s->setAttribute(PDO::ATTR_CASE, 1), $s->errorInfo());
