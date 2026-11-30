<?php
// A statement PDO::query() makes that fails as it runs: PDO keeps it, made with no constructor
// run, until the connection's next query(), exec() or prepare(), or until the connection goes,
// as the handles of the objects a page makes meanwhile show; in silent mode too. A statement
// whose engine refuses past its first row runs, and the fetch that reaches that place fails.
$p = new PDO('sqlite::memory:');
$bad = 'select abs(-9223372036854775808)';
function caught(PDO $p, $q) { try { $p->query($q); } catch (PDOException $e) { echo 'caught ', spl_object_id($e), ' ', $e->getMessage(), "\n"; } }
$a = new stdClass;
echo 'a ', spl_object_id($a), "\n";
caught($p, $bad);
$b = new stdClass;
echo 'b ', spl_object_id($b), "\n";
$s = $p->query('select 1');
echo 's ', spl_object_id($s), "\n";
$c = new stdClass;
echo 'c ', spl_object_id($c), "\n";
unset($b, $c, $s);
echo "-- then exec\n";
caught($p, $bad);
$p->exec('select 1');
$x = new stdClass;
echo 'x ', spl_object_id($x), "\n";
unset($x);
echo "-- then prepare\n";
caught($p, $bad);
$st = $p->prepare('select 1');
$x = new stdClass;
echo 'x ', spl_object_id($x), ' st ', spl_object_id($st), "\n";
unset($x, $st);
echo "-- twice\n";
caught($p, $bad);
caught($p, $bad);
$x = new stdClass;
echo 'x ', spl_object_id($x), "\n";
unset($x);
echo "-- the other calls that let it go, and those that keep it\n";
function x() { $x = new stdClass; echo 'x ', spl_object_id($x), "\n"; }
foreach (['quote', 'getAttribute', 'setAttribute', 'lastInsertId', 'errorCode', 'errorInfo', 'inTransaction', 'beginTransaction'] as $m) {
    caught($p, $bad);
    echo "$m: ";
    if ($m == 'quote') { $p->quote('a'); }
    if ($m == 'getAttribute') { $p->getAttribute(PDO::ATTR_ERRMODE); }
    if ($m == 'setAttribute') { $p->setAttribute(PDO::ATTR_CASE, PDO::CASE_NATURAL); }
    if ($m == 'lastInsertId') { $p->lastInsertId(); }
    if ($m == 'errorCode') { $p->errorCode(); }
    if ($m == 'errorInfo') { $p->errorInfo(); }
    if ($m == 'inTransaction') { $p->inTransaction(); }
    if ($m == 'beginTransaction') { $p->beginTransaction(); $p->rollBack(); }
    x();
    $p->query('select 1');
}
echo "-- silent\n";
$p->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_SILENT);
var_dump($p->query($bad));
var_dump($p->errorInfo());
$x = new stdClass;
echo 'x ', spl_object_id($x), "\n";
unset($x);
var_dump($p->query('select 1')->fetchAll());
$x = new stdClass;
echo 'x ', spl_object_id($x), "\n";
unset($x);
$p->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_EXCEPTION);
echo "-- the connection goes\n";
$q = new PDO('sqlite::memory:');
caught($q, $bad);
$x = new stdClass;
echo 'x ', spl_object_id($x), "\n";
unset($x, $q);
$x = new stdClass;
echo 'x after ', spl_object_id($x), "\n";
unset($x);
echo "-- a statement class\n";
class St extends PDOStatement {
    protected function __construct() { echo "constructed\n"; }
}
$p->setAttribute(PDO::ATTR_STATEMENT_CLASS, ['St']);
caught($p, $bad);
echo "before the next\n";
$p->query('select 1');
echo "after the next\n";
$p->setAttribute(PDO::ATTR_STATEMENT_CLASS, ['PDOStatement']);
echo "-- past the first row\n";
$s = $p->query('select 1 union all select abs(-9223372036854775808)');
var_dump($s->fetch(PDO::FETCH_NUM));
try { $s->fetch(); } catch (PDOException $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; var_dump($s->errorInfo()); }
try { $p->query('select 1 union all select abs(-9223372036854775808)')->fetchAll(); } catch (PDOException $e) { echo 'fetchAll ', $e->getMessage(), "\n"; }
$s = $p->prepare('select ? union all select abs(-9223372036854775808)');
var_dump($s->execute([5]));
var_dump($s->fetchColumn());
try { $s->fetchColumn(); } catch (PDOException $e) { echo 'fetchColumn ', $e->getMessage(), "\n"; }
$p->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_SILENT);
$s = $p->query('select 1 union all select abs(-9223372036854775808)');
var_dump($s->fetch(PDO::FETCH_NUM), $s->fetch(), $s->errorCode());
foreach ([$p->query('create table z (a unique); insert into z values (1); insert into z values (1)'), $p->query('select raise(abort, \'x\')')] as $r) {
    var_dump($r);
}
var_dump($p->errorInfo());
