<?php
function g1() { yield 'a' => 1; yield 'b' => 2; }
function g2() { echo "[s]"; $x = yield 1; echo "[x=$x]"; $y = yield 2; echo "[y=$y]"; return 9; }
function g3() { while (true) { $v = yield; if ($v === null) return; echo "<$v>"; } }
function g4() { $x = yield 'first'; yield "got $x"; yield 'last'; }
function g5() { echo "[s]"; yield 1; }
echo "1: "; $g = g1(); var_dump($g->current(), $g->key());
echo "2: "; $g = g1(); $g->next(); var_dump($g->current(), $g->key());
echo "3: "; $g = g1(); $g->next(); $g->next(); var_dump($g->valid(), $g->current(), $g->key());
echo "4: "; $g = g1(); var_dump($g->valid());
echo "5: "; $g = g5(); echo "[made]"; $g->valid(); echo "\n";
echo "6: "; $g = g5(); echo "[made]"; $g->key(); echo "\n";
echo "7: "; $g = g5(); $g->next(); var_dump($g->valid());
echo "8: "; $g = g2(); $r = $g->send('A'); echo "|r=", var_export($r, true), "\n";
echo "9: "; $g = g2(); $g->current(); $r = $g->send('A'); echo "|r=$r\n";
echo "10: "; $g = g2(); $g->send('A'); $r = $g->send('B'); echo "|r=", var_export($r, true), "|ret=", $g->getReturn(), "\n";
echo "11: "; $g = g3(); $g->current(); $g->send('p'); $g->send('q'); $g->send(null); var_dump($g->valid());
echo "12: "; $g = g4(); echo $g->current(), "|", $g->send('X'), "|"; $g->next(); echo $g->current(), "\n";
echo "13: "; $g = g4(); echo $g->send('Y'), "\n";
echo "14: "; $g = g2(); foreach ($g as $v) { echo $v; } echo "|ret=", $g->getReturn(), "\n";
echo "15: "; $g = g1(); $g->rewind(); echo $g->current(), "\n";
echo "16: "; $g = g1(); foreach ($g as $k => $v) {} var_dump($g->valid(), $g->current(), $g->key());
echo "17: "; $g = g2(); $g->next(); $g->next(); $g->next(); echo "|ret=", $g->getReturn(), "\n";
echo "18: "; $g = g1(); $g->next(); $g->next(); var_dump($g->send('z'));
echo "19: "; $g = g1(); foreach ($g as $k => $v) { echo $k; $g->next(); } echo "\n";
echo "20: "; function g6() { $r = yield 1; echo "[r=", var_export($r, true), "]"; yield 2; } $g = g6(); foreach ($g as $v) { echo $v; } echo "\n";
echo "21: "; function g7() { $a = yield 1; $b = yield 2; return [$a, $b]; } $g = g7(); $g->current(); $g->send(10); $g->send(20); echo json_encode($g->getReturn()), "\n";
echo "22: "; function g8() { return 5; yield; } $g = g8(); var_dump($g->valid()); echo $g->getReturn(), "\n";
echo "23: "; function g9() { yield 1; return null; } $g = g9(); foreach ($g as $v) {} var_dump($g->getReturn());
echo "24: "; function g10() { yield 1; } $g = g10(); foreach ($g as $v) {} var_dump($g->getReturn());
echo "25: "; $g = g4(); echo $g->current(); echo $g->current(); $g->next(); echo "|", $g->current(), "\n";
echo "26: "; function g11() { $x = yield; return $x; } $g = g11(); $g->send('only'); echo $g->getReturn(), "\n";
echo "27: "; $g = (function () { $s = 0; while (true) { $s += yield $s; } })(); $g->current(); $g->send(3); echo $g->send(4), "\n";
