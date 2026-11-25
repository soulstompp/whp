<?php
// What PHP lets go of as it throws for an operator or an offset, and when: each destructor's line.
class D { public $n; function __construct($n) { $this->n = $n; } function __destruct() { echo "dtor {$this->n}\n"; } }
function f() {
    try { $r = new D(1) + 1; } catch (TypeError $e) { echo "caught: ", $e->getMessage(), "\n"; }
    echo "after f\n";
}
f();
try { $x = 1 % 0; } catch (DivisionByZeroError $e) { echo get_class($e), " ", $e->getLine(), "\n"; }
function g($a) { return $a / 0; }
try { g(new D(2)); } catch (Error $e) { echo "g: ", $e->getMessage(), "\n", $e->getTraceAsString(), "\n"; }
echo "mid\n";
$s = "abc";
try { $s[0] .= new D(3); } catch (Error $e) { echo "s: ", $e->getMessage(), "\n"; }
$i = 5;
try { $i[new D(4)] = new D(5); } catch (Error $e) { echo "i: ", $e->getMessage(), "\n"; }
$arr = [];
try { $arr[new D(6)] = 1; } catch (TypeError $e) { echo "arr: ", $e->getMessage(), "\n"; }
try { $q = [new D(7), new D(8)] + 5; } catch (TypeError $e) { echo "plus: ", $e->getMessage(), "\n"; }
try { echo match(new D(9)) { 1 => 'x' }; } catch (\UnhandledMatchError $e) { echo "m: ", $e->getMessage(), "\n"; }
try { $l = [PHP_INT_MAX => 1]; $l[] = new D(10); } catch (Error $e) { echo "full: ", $e->getMessage(), "\n"; }
try { $l2 = [PHP_INT_MAX => 1, new D(11)]; } catch (Error $e) { echo "full2: ", $e->getMessage(), "\n"; }
try { intdiv(1, 0); } catch (DivisionByZeroError $e) { echo $e->getTraceAsString(), "\n"; }
try { $t = [PHP_INT_MAX => 0]; array_push($t, 5); } catch (Error $e) { echo $e->getTraceAsString(), "\n"; }
try { $u = 5; unset($u[0]); } catch (Error $e) { echo "u: ", $e->getMessage(), "\n"; }
function h() { $local = new D(12); return ~[]; }
try { h(); } catch (TypeError $e) { echo "h: ", $e->getMessage(), "\n"; }
$i = 5; $arr = []; $s = "abc";
try { $arr[new D(1 + 100)] = new D(2 + 100); } catch (Error $e) { echo "a\n"; }
try { $arr[new D(3 + 100)][new D(4 + 100)] = new D(5 + 100); } catch (Error $e) { echo "b\n"; }
try { $arr['x'][new D(6 + 100)] = new D(7 + 100); } catch (Error $e) { echo "c\n"; }
try { $i[new D(8 + 100)] .= new D(9 + 100); } catch (Error $e) { echo "d\n"; }
try { $arr[new D(10 + 100)] .= new D(11 + 100); } catch (Error $e) { echo "e\n"; }
try { $s[new D(12 + 100)] = new D(13 + 100); } catch (Error $e) { echo "f\n"; }
try { $x = [new D(14 + 100) => new D(15 + 100)]; } catch (Error $e) { echo "g\n"; }
try { $x = [new D(16 + 100), new D(17 + 100) => 1]; } catch (Error $e) { echo "h\n"; }
try { $x = new D(18 + 100) + new D(19 + 100); } catch (Error $e) { echo "i\n"; }
try { $x = $arr[new D(20 + 100)]; } catch (Error $e) { echo "j\n"; }
try { $x = [new D(21 + 100)] - 1; } catch (Error $e) { echo "k\n"; }
echo "end\n";
