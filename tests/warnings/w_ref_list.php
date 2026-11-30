<?php
// A list bound by reference to a call's value: from a call that returns by reference its places
// are bound into it; otherwise PHP's notice for each place bound by reference.
function f() { return [1]; }
function g() { return ['k' => 3, 'm' => 4]; }
function &fr() { static $s = [1]; return $s; }
$z = 0; $a = &$z;
[&$a] = f();
var_dump($a, $z);
[&$b, &$c] = f();
var_dump($b, $c);
['k' => &$d, 'm' => $e] = g();
var_dump($d, $e);
list(&$e2) = f();
var_dump($e2);
$r = ([&$p] = f());
var_dump($r);
[&$q] = fr();
$q = 9;
var_dump(fr());
$fn = 'f';
[&$s] = $fn();
var_dump($s);
echo "end\n";
