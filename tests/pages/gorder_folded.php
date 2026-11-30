<?php
// A right operand of `&&`, `||`, `and` or `or` whose constant left decides it is not compiled,
// so the variables only it names are made at run time and go in that order at the request's
// end; a left that does not decide it, or `??` after `null`, leaves its right named.
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
function f() {
    false && $fz;
    $fy ?? null;
    $n = 'fz'; $$n = new D('fz'); $b = new D('fb'); $n = 'fy'; $$n = new D('fy');
    echo "f returns\n";
}
f();
$b = new D('b');
include 'inc/inc_gorder_folded.php';
$c = new D('c');
echo "end\n";
false && $d1;
true || $d2;
false and $d3;
true or $d4;
!true && $d5;
$q = 0 && ($d6 || $d7);
(false && $q) || $k1;
null ?? $k2;
$k3 && $k4;
$k5 || false;
true && $k6;
false || $k7;
