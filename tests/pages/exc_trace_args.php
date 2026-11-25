<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function show($e) { foreach ($e->getTrace() as $i => $t) { echo "#$i ", $t['line'] ?? '-', " ", $t['class'] ?? '', $t['type'] ?? '', $t['function'], "(", isset($t['args']) ? count($t['args']) : 'x', ") "; } echo "\n"; }
function f($a, $b = 2) { return new Exception("f"); }
show(f(1));
show(f(1, 2));
class C { function m($x) { return new Exception("m"); } static function s() { return (new C)->m([1]); } function __get($n) { return new Exception("get"); } function __call($n, $a) { return new Exception("call"); } }
show(C::s());
show((new C)->zz);
show((new C)->q(1, 2));
class AA implements ArrayAccess { function offsetGet($k): mixed { return new Exception("og"); } function offsetExists($k): bool { return true; } function offsetSet($k, $v): void {} function offsetUnset($k): void {} }
$aa = new AA; show($aa['k']);
class T { function __toString(): string { throw new Exception("ts"); } }
try { echo "a" . new T . "b"; } catch (Exception $e) { show($e); }
class DD { function __destruct() { show(new Exception("d")); } }
function g() { $d = new DD; }
g();
$d = new DD; unset($d);
function byref(&$r) { $r = 5; return new Exception("r"); }
$v = 1; $e = byref($v); var_dump($e->getTrace()[0]['args']);
function objs($o) { $o = null; return new Exception("o"); }
$e = objs(new D('x')); echo "after-objs "; var_dump($e->getTrace()[0]['args']); unset($e); echo "\n";
class Ctor { function __construct($a) { $this->e = new Exception("c"); } public $e; }
show((new Ctor(5))->e);

class P { function m() { return new Exception; } static function s() { return new Exception; } }
class Q extends P {}
trait Tr { function t() { return new Exception; } }
class U { use Tr; }
foreach ([(new Q)->m(), Q::s(), (new U)->t()] as $e) { $t = $e->getTrace()[0]; echo $t['class'], $t['type'], $t['function'], "\n"; }
echo "end\n";
