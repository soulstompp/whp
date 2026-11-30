<?php
// An operator written across lines is on the line its last operand leaves PHP's compiler, and
// reads a variable among its operands there: a literal's, a variable's, a call's last argument,
// a call with none its `(`, an array of constants its first element's value, an empty array its
// `]`, a variable assigned its own, a closure its `}`, an arrow function the token after it.
// A cast, a unary operator, print and clone are on the line their operand leaves.
function f($x = 0) { return $x; }
class O { public $p = 1; function m($x = 0) { return 1; } }
$o = new O; $a = [5]; $v = 3; $w = 4;
$r = $u1
.
1
;
$r = $u2
.
f(
1
)
;
$r = $u3
.
f(
)
;
$r = $u4
.
$o
->
p
;
$r = $u5
.
$a
[
0
]
;
$r = $u6
.
[
1,
2
][0]
;
$r = $u7
===
[
'a' =>
1,
2
]
;
$r = $u8
===
[
]
;
$r = $u9
===
($x =
1
)
;
$r = $u10
===
function () {
  return 1;
}
;
$r = $u11
===
(fn () =>
  1
)
;
$r = $u12
.
$u13;
$r = $u14
+
$u15
+
1;
$r = "x"
.
[
];
$r = "x" .
<<<EOT
a$v
b
EOT
;
$r = $u16
===
($o
instanceof
O)
;
$r = $u17
===
O::class
;
try { $r = 1
 %
 0
 ;
} catch (DivisionByZeroError $e) { echo $e->getLine(), "\n"; }
try { $r = []
 -
 1
 ;
} catch (TypeError $e) { echo $e->getLine(), " ", $e->getMessage(), "\n"; }
$r = (string)
  [];
$r = (int)
  $u18;
try { $r = -
[
]; } catch (Error $e) { echo $e->getLine(), "\n"; }
try { $r = ~
[
1
]; } catch (Error $e) { echo $e->getLine(), "\n"; }
print
[
1, $o
]
;
echo "\n";
try { $r = clone
1
; } catch (Error $e) { echo $e->getLine(), "\n"; }
echo "end\n";
