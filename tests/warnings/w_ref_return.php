<?php
// A function that returns by reference returning what is no variable: PHP's notice, the value
// returned in a reference of its own.
function &f() { return 1; }
function &g() { $a = 1; return $a + 1; }
function &h() { return h2(); }
function h2() { return 3; }
function &k() { static $s = [1]; return $s[0]; }
function &n() { return null; }
function &bare() { return; }
function &none() { }
function &arr() { return [1, 2]; }
echo "a\n";
$x = &f(); var_dump($x);
$y = f(); var_dump($y);
$z = &g(); var_dump($z);
$q = &h(); var_dump($q);
$k = &k(); var_dump($k);
$nn = &n(); var_dump($nn);
var_dump(bare());
var_dump(none());
$ar = &arr(); $ar[] = 3; var_dump($ar);
$cl = function &() { return 8; }; $c = &$cl(); var_dump($c);
$af = fn&() => 9; $c2 = &$af(); var_dump($c2);
var_dump(@f());
echo "b\n";
