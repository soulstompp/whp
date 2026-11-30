<?php
function kv($g) { $o = []; foreach ($g as $k => $v) { $o[] = var_export($k, true) . "=>" . var_export($v, true); } return implode(" ", $o); }
function inner() { yield 1; yield 2; return 'ret'; }
function innerk() { yield 'a' => 1; yield 'b' => 2; }
function f1() { yield 0; yield from inner(); yield 3; }
function f2() { yield from [10, 20]; yield 30; }
function f3() { yield from ['x' => 1, 'y' => 2]; }
function f4() { $r = yield from inner(); yield $r; }
function f5() { yield from innerk(); yield 'c'; }
function f6() { yield 'p'; yield from [5 => 'q', 'r']; yield 's'; }
function f7() { yield from f1(); }
function f9() { $r = yield from [1, 2]; yield var_export($r, true); }
function f10() { yield 1; yield from [7 => 'a']; yield 'b'; }
function f11() { yield from inner(); yield from inner(); }
function echoer() { while (true) { $v = yield; if ($v === null) return 'done'; echo "<$v>"; } }
function f12() { $r = yield from echoer(); echo "[$r]"; yield 'after'; }
function f13() { yield 'out1'; $x = yield from (function () { $a = yield 'in1'; echo "[in got $a]"; return 'ir'; })(); echo "[outer got $x]"; }
function f14() { yield from (fn() => yield 'arrow')(); }
function f15() { yield from []; return 'empty'; }
function f16() { $g = inner(); yield from $g; yield $g->getReturn(); }
function f17() { yield 5 => 'a'; yield from (function () { yield 'b'; yield 'c'; })(); yield 'd'; }
echo "1: ", kv(f1()), "\n";
echo "2: ", kv(f2()), "\n";
echo "3: ", kv(f3()), "\n";
echo "4: ", kv(f4()), "\n";
echo "5: ", kv(f5()), "\n";
echo "6: ", kv(f6()), "\n";
echo "7: ", kv(f7()), "\n";
echo "9: ", kv(f9()), "\n";
echo "10: ", kv(f10()), "\n";
echo "11: ", kv(f11()), "\n";
echo "12: "; $g = f12(); $g->current(); $g->send('a'); $g->send('b'); echo $g->send(null), "\n";
echo "13: "; $g = f13(); echo $g->current(); echo $g->send('S1'); $g->send('S2'); echo "\n";
echo "14: ", kv(f14()), "\n";
echo "15: "; $g = f15(); foreach ($g as $v) {} echo $g->getReturn(), "\n";
echo "16: ", kv(f16()), "\n";
echo "17: ", json_encode(iterator_to_array(f1())), "\n";
echo "18: ", json_encode(iterator_to_array(f1(), false)), "\n";
echo "19: ", kv(f17()), "\n";
echo "20: "; $g = f1(); $g->next(); $g->next(); echo $g->key(), "=>", $g->current(), "\n";
echo "21: "; $i = inner(); $g = (function () use ($i) { yield from $i; })(); foreach ($g as $v) { echo $v; } echo $i->getReturn(), "\n";
echo "22: "; $shared = inner(); $a = (function () use ($shared) { yield from $shared; })(); $b = (function () use ($shared) { yield from $shared; })(); echo $a->current(), $b->current(); $a->next(); echo $a->current(), $b->current(), "\n";
echo "23: ", json_encode(iterator_to_array(f6())), "\n";
echo "24: ", kv((function () { yield 1; yield from [1 => 'x']; yield 'y'; })()), "\n";
