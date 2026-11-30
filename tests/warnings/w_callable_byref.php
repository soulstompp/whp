<?php
function inc(&$x) { $x++; return $x; }
class C { static function m(&$a, $b, &$c) { return $a . $b . $c; } function n(&$q) { return $q; } }
$v = 1;
var_dump(call_user_func('inc', $v));
echo $v, "\n";
var_dump(call_user_func(['C', 'm'], 1, 2, 3));
var_dump(call_user_func('C::m', 'a', 'b', 'c'));
var_dump(call_user_func([new C, 'n'], 7));
var_dump(@call_user_func('inc', $v));
$f = function (&$z) { return $z * 2; };
var_dump(call_user_func($f, 4));
echo "end\n";
