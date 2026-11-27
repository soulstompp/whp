<?php
// The ids PHP gives the objects made around a foreach over a page's own Iterator or
// IteratorAggregate: PHP makes one object of its own for the walk once it has the iterator,
// which goes after the iterator when the walk ends; an aggregate the walk alone holds goes once
// the iterator's first valid() has answered.
class O {}
class It implements Iterator {
    private $i = 0;
    function __construct(private array $a) { echo "it", spl_object_id($this), " "; }
    function __destruct() { echo "~it", spl_object_id($this), " "; }
    function current(): mixed { $o = new O; echo "cur", spl_object_id($o), " "; return $this->a[$this->i]; }
    function key(): mixed { return $this->i; }
    function next(): void { $this->i++; }
    function rewind(): void { $o = new O; echo "rewind", spl_object_id($o), " "; $this->i = 0; }
    function valid(): bool { $o = new O; echo "valid", spl_object_id($o), " "; return $this->i < count($this->a); }
}
class Agg implements IteratorAggregate {
    function getIterator(): Iterator { $o = new O; echo "get", spl_object_id($o), " "; return new It([1, 2]); }
    function __destruct() { echo "~agg", spl_object_id($this), " "; }
}
function ids() {
    $a = new O; $b = new O; $c = new O; $d = new O;
    echo "| ", spl_object_id($a), spl_object_id($b), spl_object_id($c), spl_object_id($d), "\n";
}
function spread(...$a) { $o = new O; echo "f", spl_object_id($o), " "; }
function each_of($g) { foreach ($g as $v) { echo "f$v "; return $v; } }
$g = new Agg;
echo "by value: "; foreach ($g as $v) { echo "v$v "; } ids();
echo "by key: "; foreach ($g as $k => $v) { echo "k$k "; } ids();
echo "break: "; foreach ($g as $v) { echo "v$v "; break; } ids();
echo "continue: "; foreach ($g as $v) { if ($v == 1) { continue; } echo "v$v "; } ids();
echo "nested: "; foreach ($g as $v) { foreach ($g as $w) { echo "$v$w "; } } ids();
echo "nested break: "; foreach ($g as $v) { foreach ($g as $w) { echo "$v$w "; break; } } ids();
echo "list: "; foreach (new It([[1, 2]]) as [$x, $y]) { echo "$x$y "; } ids();
echo "temp aggregate: "; foreach (new Agg as $v) { echo "v$v "; } ids();
echo "temp iterator: "; foreach (new It([1]) as $v) { echo "v$v "; } ids();
$t = new It([1]);
echo "iterator held: "; foreach ($t as $v) { echo "v$v "; } ids();
echo "same iterator nested: "; foreach ($t as $v) { foreach ($t as $w) { echo "$v$w "; } } ids();
unset($t);
echo "in a function: "; echo each_of($g), " "; ids();
echo "thrown: "; try { foreach ($g as $v) { throw new Exception("x"); } } catch (Exception $e) { echo "caught", spl_object_id($e), " "; } unset($e); ids();
echo "by reference: "; try { foreach (new It([1]) as &$v) {} } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), " ", spl_object_id($e), " "; } unset($e); ids();
$x = new stdClass; $x->p = 1;
echo "object by value: "; foreach ($x as $v) { $q = new O; echo "q", spl_object_id($q), " "; } unset($q); ids();
echo "object by reference: "; foreach ($x as &$v) { $q = new O; echo "q", spl_object_id($q), " "; } unset($v, $q); ids();
echo "iterator_to_array: ", count(iterator_to_array($g)), " "; ids();
echo "iterator_count: ", iterator_count(new It([1, 2])), " "; ids();
echo "spread: "; spread(...$g); ids();
echo "end\n";
