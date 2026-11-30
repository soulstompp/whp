<?php
class C implements Countable { public $r; #[\ReturnTypeWillChange] function count() { return $this->r; } }
$c = new C;
foreach (["7", 7.9, true, null, "abc", [1]] as $r) { $c->r = $r; var_dump(count($c)); }
class A implements ArrayAccess {
    public $r;
    #[\ReturnTypeWillChange] function offsetExists($o) { return $this->r; }
    #[\ReturnTypeWillChange] function offsetGet($o) { return "g"; }
    #[\ReturnTypeWillChange] function offsetSet($o, $v) { return "s"; }
    #[\ReturnTypeWillChange] function offsetUnset($o) { return "u"; }
}
$a = new A;
foreach ([1, 0, "0", "", [], null, "x"] as $r) { $a->r = $r; var_dump(isset($a['k']), empty($a['k']), $a['k'] ?? 'd'); }
var_dump($a['z'] = 5);
class I implements Iterator {
    public $n = 0; public $v;
    #[\ReturnTypeWillChange] function current() { return $this->n; }
    #[\ReturnTypeWillChange] function key() { return $this->n; }
    #[\ReturnTypeWillChange] function next() { $this->n++; return "nx"; }
    #[\ReturnTypeWillChange] function rewind() { $this->n = 0; return "rw"; }
    #[\ReturnTypeWillChange] function valid() { return $this->n < 3 ? $this->v : 0; }
}
$i = new I;
foreach ([1, "yes", 2.0] as $v) { $i->v = $v; foreach ($i as $k => $x) echo "$k=$x "; echo "\n"; }
echo count(new C, COUNT_RECURSIVE) ?? '', "\n";
