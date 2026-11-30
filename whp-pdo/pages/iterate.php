<?php
// foreach over a statement: its rows in its fetch mode, keyed from 0 by each iteration, from
// where its cursor stands; a second foreach goes on where the first stopped, and one after the
// last row gives none; getIterator()'s InternalIterator, which fetches as it is made and cannot
// be rewound once it has moved; and the variables bound to its columns.
$p = new PDO('sqlite::memory:');
$p->exec('create table t (a integer, b text)');
$p->exec("insert into t values (1, 'x'), (2, 'y'), (3, 'z')");
function show($label, Throwable $e) {
    echo $label, ': ', get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), "\n";
}
function line($r) {
    if (!is_array($r)) {
        return var_export($r, true);
    }
    $o = [];
    foreach ($r as $k => $v) {
        $o[] = "$k=" . var_export($v, true);
    }
    return implode(' ', $o);
}
$s = $p->query('select * from t');
foreach ($s as $k => $row) {
    echo $k, ' ';
    var_dump($row);
    break;
}
echo "second\n";
foreach ($s as $k => $row) {
    echo $k, ' ', line($row), "\n";
}
echo "third\n";
foreach ($s as $k => $row) {
    echo $k, ' ', line($row), "\n";
}
$s = $p->query('select * from t', PDO::FETCH_ASSOC);
$s->fetch();
echo "partly fetched\n";
foreach ($s as $k => $row) {
    echo $k, ' ', line($row), "\n";
}
$s->execute();
echo "run again\n";
foreach ($s as $k => $row) {
    echo $k, ' ', line($row), "\n";
}
$s = $p->prepare('select * from t');
$s->setFetchMode(PDO::FETCH_NUM);
$s->execute();
$it = $s->getIterator();
var_dump($it, get_class($it), $it instanceof Iterator, $it instanceof Traversable);
var_dump($it->valid(), $it->key(), $it->current());
$it->rewind();
var_dump($it->key());
$it->next();
var_dump($it->key(), $it->current());
try { $it->rewind(); } catch (Error $e) { show('rewind', $e); }
$it2 = $s->getIterator();
var_dump($it2->key(), $it2->current());
foreach ($s as $k => $row) {
    echo "never $k\n";
}
$it2->next();
var_dump($it2->valid(), $it2->key(), $it2->current());
$it2->next();
var_dump($it2->valid());
try { $it2->rewind(); } catch (Error $e) { show('rewind at the end', $e); }
unset($s);
var_dump($it->key());
try { new InternalIterator(); } catch (Error $e) { show('new', $e); }
try { $copy = clone $it; } catch (Error $e) { show('clone', $e); }
$s = $p->query('select * from t', PDO::FETCH_COLUMN, 1);
foreach ($s as $k => $v) {
    echo "$k $v\n";
}
$s = $p->query('select * from t', PDO::FETCH_OBJ);
foreach ($s as $k => $v) {
    echo "$k ";
    var_dump($v);
}
var_dump(iterator_to_array($p->query('select a from t', PDO::FETCH_NUM)));
var_dump(iterator_count($p->query('select a from t')));
class Row {
    public $a;
    public $b;
    public function __construct() {
        echo "made ", var_export($this->a, true), "\n";
    }
}
$s = $p->query('select * from t', PDO::FETCH_CLASS, 'Row');
foreach ($s as $k => $v) {
    echo "$k ";
    var_dump($v);
}
$s = $p->query('select * from t', PDO::FETCH_CLASS | PDO::FETCH_PROPS_LATE, 'Row');
foreach ($s as $k => $v) {
    echo "$k ", $v->a, "\n";
}
$s = $p->prepare('select a, b from t');
$s->bindColumn(2, $b);
$s->execute();
foreach ($s as $k => $row) {
    echo "$k ", line($row), ' ', $b, "\n";
}
$s = $p->query('select a from t', PDO::FETCH_BOUND);
$s->bindColumn(1, $a);
foreach ($s as $k => $v) {
    echo "$k ", var_export($v, true), " $a\n";
}
var_dump($s instanceof Traversable, $s instanceof IteratorAggregate, $s instanceof Iterator);
foreach ($p->query('select a from t') as $row) {
    $s = null;
    echo $row['a'], "\n";
}
