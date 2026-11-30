<?php
// A call's result passed to a parameter taken by reference: PHP's notice, the value passed in a
// reference of its own.
function f(&$x) { $x = 2; return $x; }
function g() { return 1; }
function &gr() { static $s = 1; return $s; }
class C { public $p = [1, 2]; function m() { return [1, 2]; } static function s() { return [3, 4]; }
  function &mr() { static $q = 7; return $q; } }
$o = new C;
echo "a\n";
var_dump(f(g()));
var_dump(f(gr()), gr());
var_dump(end($o->m()));
var_dump(end(C::s()));
var_dump(reset($o->m()), next(C::s()));
var_dump(f($o->mr()), $o->mr());
var_dump(end(explode(",", "x,y")));
$fn = 'g'; var_dump(f($fn()));
var_dump(array_pop(array_keys(['q' => 1])));
var_dump(f((function () { return 5; })()));
var_dump(@f(g()));
var_dump(error_get_last()['message']);
function two(&$a, &$b) { $a++; $b++; return [$a, $b]; }
var_dump(two(g(), g()));
echo "b\n";
