<?php
// A place bound by reference to the result of a call that does not return by reference: PHP's
// notice, the place bound to a reference of its own.
function f() { return 1; }
function &fr() { static $s = 1; return $s; }
class C { public $q; }
$o = new C;
echo "a\n";
$x = &f();
var_dump($x);
$y = &fr();
$y++;
var_dump(fr());
$o->q = &f();
var_dump($o->q);
$arr = [];
$arr[0] = &f();
var_dump($arr);
$v = &strtoupper("a");
var_dump($v);
$z = 0; $w = &$z; $w = &f(); var_dump($z, $w);
$r = ($u = &f());
var_dump($r);
function inside() { $l = &f(); return $l; }
var_dump(inside());
echo "b\n";
