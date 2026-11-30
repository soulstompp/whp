<?php
// What a throwable raised as a statement is iterated shows: a foreach's steps are no call its
// trace shows, the statement's getIterator() among them; getIterator() and next() called by the
// page are; and a constructor a fetch runs inside a foreach is called from the foreach's line.
$p = new PDO('sqlite::memory:');
$p->exec('create table t (a integer, b text)');
$p->exec("insert into t values (1, 'x'), (2, 'y')");
function show(Throwable $e) {
    echo get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), "\n", $e->getTraceAsString(), "\n";
    echo count($e->getTrace()), " frames\n";
}
function walk($s) {
    foreach ($s as $k => $r) {
        echo "row $k\n";
    }
}
$s = $p->prepare('select a, b from t');
$s->execute();
$s->bindColumn(3, $x);
try { walk($s); } catch (ValueError $e) { show($e); }
$s = $p->prepare('select a, b from t');
$s->execute();
$s->bindColumn(2, $x);
try {
    foreach ($s as $k => $r) {
        echo "row $k $x\n";
        $s->bindColumn(3, $y);
    }
} catch (ValueError $e) {
    show($e);
}
$s = $p->prepare('select a, b from t');
$s->execute();
$it = $s->getIterator();
$s->bindColumn(3, $x);
try { $it->next(); } catch (ValueError $e) { show($e); }
$s = $p->prepare('select a, b from t');
$s->execute();
$s->bindColumn(3, $x);
try { $it = $s->getIterator(); } catch (ValueError $e) { show($e); }
class Row {
    public $a;
    public function __construct() {
        if ($this->a == 2) {
            throw new RuntimeException("no $this->a");
        }
    }
}
$s = $p->query('select a from t', PDO::FETCH_CLASS, 'Row');
try {
    foreach ($s as $k => $r) {
        echo "got ", $r->a, "\n";
    }
} catch (RuntimeException $e) {
    show($e);
}
function rows($p) {
    foreach ($p->query('select a from t', PDO::FETCH_CLASS, 'Row') as $r) {
        echo "got ", $r->a, "\n";
    }
}
try { rows($p); } catch (RuntimeException $e) { show($e); }
