<?php
// A callable parameter given each kind of closure: a closure, an arrow function and the
// first-class callables of a built-in, a function, a method and a static method.
function f(callable $c) { return $c("2"); }
function g($x) { return "g$x"; }
class C {
    public static function m($x) { return "m$x"; }
    public function i($x) { return "i$x"; }
}
$o = new C;
echo f(fn($x) => "arrow$x"), "\n";
echo f(function ($x) { return "closure$x"; }), "\n";
echo f(strlen(...)), "\n";
echo f(g(...)), "\n";
echo f($o->i(...)), "\n";
echo f(C::m(...)), "\n";
$kept = fn($x) => "kept$x";
echo f($kept), f($kept), "\n";
