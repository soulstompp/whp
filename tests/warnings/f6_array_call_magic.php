<?php
// A callable of an object and a method its class lacks, or the code may not reach, is its
// class's __call, given the name: called as a value, by call_user_func() and by a built-in.
class A {
    function __call($n, $a) { echo "__call $n ", json_encode($a), "\n"; return "r$n"; }
    static function __callStatic($n, $a) { echo "__callStatic $n ", json_encode($a), "\n"; return "s$n"; }
    private function priv($x) { return "priv"; }
    function test() { var_dump([$this, 'priv'](1)); var_dump([$this, 'nope'](2)); }
}
$o = new A;
var_dump([$o, 'missing'](1, 2));
$c = [$o, 'other'];
var_dump($c());
var_dump($c(...['x' => 1]));
var_dump(call_user_func([$o, 'cuf'], 3));
var_dump(call_user_func_array([$o, 'cufa'], [4, 5]));
var_dump(array_map([$o, 'mapped'], [1]));
var_dump([$o, 'priv'](5));
$o->test();
var_dump(['A', 'stat'](1));
var_dump(is_callable([$o, 'missing']));
class D {
    function __call($n, $a) { echo "call $n\n"; return $this; }
    function __destruct() { echo "dtor\n"; }
}
function mk() { return [new D, 'm']; }
mk()();
echo "after\n";
$x = [new D, 'q'];
$r = $x(1);
unset($x);
echo "mid\n";
unset($r);
echo "end\n";
class P { private function p() {} }
class Q extends P { function __call($n, $a) { echo "Q $n\n"; } }
[new Q, 'p']();
class B { function __call($n, $a) { throw new Exception("B $n"); } }
try { [new B, 'x'](); } catch (Exception $e) { echo $e, "\n"; }
