<?php
function kv($g) { $o = []; foreach ($g as $k => $v) { $o[] = var_export($k, true) . "=>" . var_export($v, true); } return implode(" ", $o); }
function g1() { yield 1; yield 2; yield 3; }
function g2() { yield 'a' => 1; yield 'b' => 2; }
function g3() { yield 'x'; yield 5 => 'y'; yield 'z'; yield 'k' => 'w'; yield 'v'; }
function g4() { yield; }
function g5() { echo "[run]"; yield 1; }
function g6() { echo "[start]"; yield 1; echo "[mid]"; yield 2; echo "[end]"; }
function g7($n) { for ($i = 0; $i < $n; $i++) { yield $i => $i * $i; } }
function g8() { yield 2 => 'a'; yield 'b'; yield -5 => 'c'; yield 'd'; }
function g9() { yield 1.5 => 'f'; yield true => 't'; yield null => 'n'; yield [1] => 'arr'; }
function g10() { $x = yield; echo "[got ", var_export($x, true), "]"; }
function g11() { yield 'k' => 1; yield 'k' => 2; }
function g12() { return; yield 1; }
function g13() { if (false) { yield; } return 3; }
echo "1: ", kv(g1()), "\n";
echo "2: ", kv(g2()), "\n";
echo "3: ", kv(g3()), "\n";
echo "4: ", kv(g4()), "\n";
echo "5: "; $g = g5(); echo "[made]\n";
echo "6: "; $g = g5(); echo "[made]"; foreach ($g as $v) { echo $v; } echo "\n";
echo "7: "; foreach (g6() as $v) { echo $v; } echo "\n";
echo "8: "; foreach (g6() as $v) { echo $v; break; } echo "|\n";
echo "9: ", kv(g7(4)), "\n";
echo "10: ", kv(g8()), "\n";
echo "11: ", kv(g9()), "\n";
echo "12: "; foreach (g10() as $v) {} echo "\n";
echo "13: ", kv(g11()), "\n";
echo "14: ", json_encode(iterator_to_array(g11())), "\n";
echo "15: ", json_encode(iterator_to_array(g11(), false)), "\n";
echo "16: ", kv(g12()), "|\n";
echo "17: ", kv(g13()), "|\n";
echo "18: "; $g = g1(); var_dump($g instanceof Generator, $g instanceof Iterator, $g instanceof Traversable, get_class($g));
echo "19: "; var_dump(g1());
echo "20: "; $f = function () { yield 1; yield 2; }; echo kv($f()), "\n";
echo "21: "; $f = fn() => yield 7; echo kv($f()), "\n";
echo "22: "; $f = fn() => (yield 1) + (yield 2); echo kv($f()), "\n";
echo "23: "; function g14() { $a = yield 1; $b = yield 2; } echo kv(g14()), "\n";
echo "24: "; function g15() { foreach ([3 => 'a', 'q' => 'b'] as $k => $v) yield $k => $v; yield 'c'; } echo kv(g15()), "\n";
echo "25: "; function g16() { yield 'q' => 1; yield 'r'; } echo kv(g16()), "\n";
echo "26: ", json_encode(iterator_to_array(g8())), "\n";
echo "27: "; function g17() { $i = 0; while (true) { yield $i++; } } foreach (g17() as $v) { if ($v > 3) break; echo $v; } echo "\n";
echo "28: "; function g18($a) { yield from []; yield $a; } echo kv(g18('p')), "\n";
echo "29: "; $g = g1(); echo count(iterator_to_array($g)), "\n";
echo "30: "; function g19() { echo "<"; try { yield 1; yield 2; } finally { echo ">"; } } $g = g19(); foreach ($g as $v) { echo $v; break; } echo "|"; unset($g); echo "\n";
echo "31: "; echo implode(",", iterator_to_array((function () { yield 1; yield 2; })())), "\n";
echo "32: "; function g20() { yield yield 1; } $g = g20(); echo kv($g), "\n";
echo "33: "; var_dump(g1() == g1());
echo "34: "; $f = function () { static $n = 0; $n++; yield $n; }; echo kv($f()), kv($f()), "\n";
