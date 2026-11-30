<?php
function g1() { try { yield 1; yield 2; } finally { echo "[f1]"; } }
function g2() { try { yield 1; return 5; } finally { echo "[f2]"; } }
function g3() { try { yield 1; } finally { echo "[f3a]"; yield 2; echo "[f3b]"; } }
function g4() { foreach ([1, 2] as $v) { try { yield $v; } finally { echo "[f4:$v]"; } } }
function g5() { try { try { yield 1; } finally { echo "[in]"; } } finally { echo "[out]"; } }
function g6() { try { return 1; } finally { echo "[f6]"; } yield; }
function g7() { try { yield 1; } finally { return 7; } }
echo "1: "; foreach (g1() as $v) { echo $v; } echo "\n";
echo "2: "; foreach (g1() as $v) { echo $v; break; } echo "|after\n";
echo "3: "; $g = g1(); $g->current(); echo "|"; unset($g); echo "|unset\n";
echo "4: "; $g = g1(); echo "|"; unset($g); echo "|unset-unstarted\n";
echo "5: "; $g = g2(); foreach ($g as $v) { echo $v; } echo "|", $g->getReturn(), "\n";
echo "6: "; foreach (g3() as $v) { echo $v; } echo "\n";
echo "7: "; foreach (g4() as $v) { echo $v; } echo "\n";
echo "8: "; foreach (g4() as $v) { echo $v; break; } echo "|after\n";
echo "9: "; $g = g5(); $g->current(); $g = null; echo "|null\n";
echo "10: "; $g = g6(); var_dump($g->valid()); echo $g->getReturn(), "\n";
echo "11: "; $g = g7(); foreach ($g as $v) { echo $v; } echo "|", $g->getReturn(), "\n";
echo "12: "; function g8() { try { yield 1; } finally { echo "[f8]"; } } function run8() { $g = g8(); $g->current(); echo "[leaving]"; } run8(); echo "|returned\n";
echo "13: "; $g = g1(); $g->current(); $g = g1(); echo "|reassigned\n";
echo "14: "; $keep = g1(); $keep->current(); echo "|end\n";
