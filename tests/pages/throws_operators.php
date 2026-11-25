<?php
// What PHP throws for its operators, caught: the class, the message and the line.
class A {}
enum E { case X; }
function e($e) { echo get_class($e), ": ", $e->getMessage(), " @", $e->getLine(), "\n"; }
$o = new A; $a = []; $s = "abc"; $one = 1;
try { var_dump("abc" - "1x"); } catch (Throwable $t) { e($t); }
try { var_dump([] - "1x"); } catch (Throwable $t) { e($t); }
try { var_dump("abc" % 0); } catch (Throwable $t) { e($t); }
try { var_dump([] % 0); } catch (Throwable $t) { e($t); }
try { var_dump(1 % 0.0); } catch (Throwable $t) { e($t); }
try { var_dump("abc" << -1); } catch (Throwable $t) { e($t); }
try { var_dump("abc" | "1x"); } catch (Throwable $t) { e($t); }
try { var_dump("abc" ** "1x"); } catch (Throwable $t) { e($t); }
try { var_dump(~"abc"); } catch (Throwable $t) { e($t); }
try { var_dump(~1.0); } catch (Throwable $t) { e($t); }
try { 1 * $o; } catch (Throwable $t) { e($t); }
try { 1 + $o; } catch (Throwable $t) { e($t); }
try { 1 - $o; } catch (Throwable $t) { e($t); }
try { 1 | $o; } catch (Throwable $t) { e($t); }
try { 1 & $o; } catch (Throwable $t) { e($t); }
try { 1 ^ $o; } catch (Throwable $t) { e($t); }
try { 1 * $a; } catch (Throwable $t) { e($t); }
try { 1 + $a; } catch (Throwable $t) { e($t); }
try { 1 * $s; } catch (Throwable $t) { e($t); }
try { 1 + $s; } catch (Throwable $t) { e($t); }
try { 1 | $s; } catch (Throwable $t) { e($t); }
try { $one * $o; } catch (Throwable $t) { e($t); }
try { $one + $a; } catch (Throwable $t) { e($t); }
try { "x" * $one; } catch (Throwable $t) { e($t); }
try { $one * "x"; } catch (Throwable $t) { e($t); }
try { 2 * "x"; } catch (Throwable $t) { e($t); }
try { "x" * 2; } catch (Throwable $t) { e($t); }
try { 1 * new A; } catch (Throwable $t) { e($t); }
try { [] * new A; } catch (Throwable $t) { e($t); }
try { null * $o; } catch (Throwable $t) { e($t); }
try { 1.5 * $o; } catch (Throwable $t) { e($t); }
try { "1" * $o; } catch (Throwable $t) { e($t); }
try { [1] + $o; } catch (Throwable $t) { e($t); }
try { [1] * $o; } catch (Throwable $t) { e($t); }
try { $s * 1; } catch (Throwable $t) { e($t); }
try { $o * $one; } catch (Throwable $t) { e($t); }
try { $a == 1; $x = 1; $x *= $o; } catch (Throwable $t) { e($t); }
try { $x = 1; $x += $a; } catch (Throwable $t) { e($t); }
try { $x = [1]; $x['k'] = 1; $x['k'] += $a; } catch (Throwable $t) { e($t); }
try { -$o; } catch (Throwable $t) { e($t); }
try { -$a; } catch (Throwable $t) { e($t); }
try { var_dump(true + []); } catch (Throwable $t) { e($t); }
try { var_dump([] - true); } catch (Throwable $t) { e($t); }
try { var_dump(false * []); } catch (Throwable $t) { e($t); }
try { var_dump(1.5 / []); } catch (Throwable $t) { e($t); }
try { var_dump([] ** 2); } catch (Throwable $t) { e($t); }
try { var_dump([] % 2); } catch (Throwable $t) { e($t); }
try { var_dump(2 % []); } catch (Throwable $t) { e($t); }
try { var_dump([] | 1); } catch (Throwable $t) { e($t); }
try { var_dump([] & 1); } catch (Throwable $t) { e($t); }
try { var_dump([] ^ 1); } catch (Throwable $t) { e($t); }
try { var_dump([] << 1); } catch (Throwable $t) { e($t); }
try { var_dump(1 >> []); } catch (Throwable $t) { e($t); }
try { var_dump(new A - 1); } catch (Throwable $t) { e($t); }
try { var_dump(1 * new A); } catch (Throwable $t) { e($t); }
try { var_dump(new stdClass + new A); } catch (Throwable $t) { e($t); }
try { var_dump("abc" - 1); } catch (Throwable $t) { e($t); }
try { var_dump("abc" * "def"); } catch (Throwable $t) { e($t); }
try { var_dump("abc" % 2); } catch (Throwable $t) { e($t); }
try { var_dump(2 % "abc"); } catch (Throwable $t) { e($t); }
try { var_dump("abc" << 1); } catch (Throwable $t) { e($t); }
try { var_dump("abc" & 1); } catch (Throwable $t) { e($t); }
try { var_dump("" + 1); } catch (Throwable $t) { e($t); }
try { var_dump(" " + 1); } catch (Throwable $t) { e($t); }
try { var_dump(-[]); } catch (Throwable $t) { e($t); }
try { var_dump(+[]); } catch (Throwable $t) { e($t); }
try { var_dump(-"abc"); } catch (Throwable $t) { e($t); }
try { var_dump(+"abc"); } catch (Throwable $t) { e($t); }
try { var_dump(-new A); } catch (Throwable $t) { e($t); }
try { var_dump(~false); } catch (Throwable $t) { e($t); }
try { var_dump(~new A); } catch (Throwable $t) { e($t); }
try { var_dump(1 / 0); } catch (Throwable $t) { e($t); }
try { var_dump(1 / 0.0); } catch (Throwable $t) { e($t); }
try { var_dump(1.0 / -0.0); } catch (Throwable $t) { e($t); }
try { var_dump(0 % 0); } catch (Throwable $t) { e($t); }
try { var_dump(PHP_INT_MIN % -1); } catch (Throwable $t) { e($t); }
try { var_dump(1 << -1); } catch (Throwable $t) { e($t); }
try { var_dump(1 >> -5); } catch (Throwable $t) { e($t); }
try { var_dump(1 << 64); } catch (Throwable $t) { e($t); }
try { var_dump(intdiv(1, 0)); } catch (Throwable $t) { e($t); }
try { var_dump(intdiv(PHP_INT_MIN, -1)); } catch (Throwable $t) { e($t); }
try { var_dump(intdiv(PHP_INT_MIN, 1)); } catch (Throwable $t) { e($t); }
try { var_dump(fmod(1, 0)); } catch (Throwable $t) { e($t); }
try { var_dump(null + []); } catch (Throwable $t) { e($t); }
try { var_dump([] + null); } catch (Throwable $t) { e($t); }
try { var_dump(1 ** []); } catch (Throwable $t) { e($t); }
try { var_dump("abc" ** 2); } catch (Throwable $t) { e($t); }
try { var_dump("abc" / 0); } catch (Throwable $t) { e($t); }
try { var_dump(1 / "abc"); } catch (Throwable $t) { e($t); }
try { var_dump([] / 0); } catch (Throwable $t) { e($t); }
try { var_dump(0 / []); } catch (Throwable $t) { e($t); }
try { var_dump("5" % "0"); } catch (Throwable $t) { e($t); }
function m($v) { try { echo match($v) { "zz" => 1 }; } catch (UnhandledMatchError $t) { echo "[", $t->getMessage(), "] @", $t->getLine(), "\n"; } }
m(3); m(-7); m(PHP_INT_MIN); m(1.5); m(-0.0); m(1e100); m(0.1 + 0.2); m(NAN); m(INF); m(1.0); m(1e15);
m(true); m(false); m(null); m("abc"); m(""); m("it's"); m("back\\slash"); m("new\nline"); m("\0nul"); m("\x7f\xff");
m(str_repeat("a", 15)); m(str_repeat("a", 16)); m([]); m([1, 2]); m(new A); m(E::X); m("é");
try { echo match ($one) {
    2, 3 => "a",
    4 => "b",
}; } catch (UnhandledMatchError $t) { e($t); }
try { echo intdiv(7, 0); } catch (DivisionByZeroError $t) { e($t); echo $t->getTraceAsString(), "\n"; }
function div($x) { return intdiv(PHP_INT_MIN, $x); }
try { div(-1); } catch (ArithmeticError $t) { e($t); echo $t->getTraceAsString(), "\n"; }
echo "end\n";
