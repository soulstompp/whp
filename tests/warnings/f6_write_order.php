<?php
// A write's warnings in PHP's order: each key that is a variable not set as its step is
// reached, the step's own deprecation after it, a variable as the value once the place is.
class A implements ArrayAccess {
    function offsetExists($o): bool { return true; }
    function offsetGet($o): mixed { return 1; }
    function offsetSet($o, $v): void { echo "set\n"; }
    function offsetUnset($o): void {}
}
function f1() { $a = []; $a[$b] = $c; var_dump($a); }
function f2() { $a = []; $b = null; $a[$b] = $c; }
function f3() { $a = []; $a[$b][$c] += 1; var_dump($a); }
function f4() { $a = []; $k = null; $a[$k] = $v; }
function f5() { $a = []; $a[$b][$c] = $d; }
function f6() { $a = []; $a[$b] .= $c; }
function f7() { $a = []; $b = null; $c = null; $a[$b][$c] += 1; }
function f8() { $a = []; $a[$b][$c][$d] = $e; }
function f9() { $a = ['' => ['' => 1]]; $b = null; $a[$b][$c] += 1; var_dump($a); }
function f10() { $a = []; $a[null] = $c; }
function f11() { $a = []; $a[$b][] = $c; }
function f12() { $a = []; $a[$b][$c]++; }
function f13() { $o = new stdClass; $o->p[$b] = $c; }
function f14() { $a = []; $a[$b] ??= $c; var_dump($a); }
function f15() { $a = []; $a[$b][$c] ??= $d; }
function f16() { $a = []; $a[$b] = $c . ''; }
function f17() { $a = []; $a[$b][$c] = $d . ''; }
function f18() { $a = 5; try { $a[$b] = $c; } catch (Error $e) { echo $e->getMessage(), "\n"; } }
function f19() { $a = "str"; try { $a[$b] = $c; } catch (Error $e) { echo $e->getMessage(), "\n"; } }
function f20() { $a = []; try { $a[$b]->p = $c; } catch (Error $e) { echo $e->getMessage(), "\n"; } }
function f21() { $a = ['' => new A]; $a[$b][$c] = $d; }
function f22() { $o = new A; $o[$b] = $c; }
function f23() { $a = []; $a[$b][$c] = 1; }
function f24() { $a = []; $a[$b][$c] .= 1; }
function f25() { $a = [[]]; strlen($a[$b][$c]); }
function f26() { $a = []; [$a[$b]] = [$c]; }
function f27() { $o = new stdClass; $o->x = new stdClass; $o->x->$p = $v; }
function f28() { $a = ['' => new stdClass]; $a[$b]->$p = $c; var_dump($a); }
function f29() { $o = new stdClass; $o->{$p . 'q'} = $v; }
for ($i = 1; $i <= 29; $i++) {
    echo "-- f$i\n";
    ("f$i")();
}
