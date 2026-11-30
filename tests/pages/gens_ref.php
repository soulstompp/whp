<?php
function &refgen(array &$a) { foreach ($a as $k => &$v) { yield $k => $v; } }
function &counter() { $n = 0; while ($n < 3) { yield $n; echo "[n=$n]"; } }
function &one() { $x = 1; yield $x; echo "[x=$x]"; }
echo "1: "; $a = [1, 2, 3]; foreach (refgen($a) as &$v) { $v *= 10; } unset($v); echo implode(",", $a), "\n";
echo "2: "; $a = [1, 2, 3]; foreach (refgen($a) as $v) { $v *= 10; } echo implode(",", $a), "\n";
echo "3: "; foreach (counter() as &$n) { $n++; } unset($n); echo "\n";
echo "4: "; foreach (one() as &$x) { $x = 5; } unset($x); echo "\n";
echo "5: "; foreach (one() as $x) { $x = 5; } echo "\n";
echo "6: "; $a = ['p' => 1]; foreach (refgen($a) as $k => &$v) { $v = "$k!"; } unset($v); echo $a['p'], "\n";
echo "7: "; $g = one(); $r = $g->current(); $r = 9; $g->next(); echo "\n";
echo "8: "; function &gl() { global $G; yield $G; } $G = 1; foreach (gl() as &$v) { $v = 2; } unset($v); echo $G, "\n";
echo "9: "; function &arrref() { $arr = [1]; yield $arr[0]; echo "[", $arr[0], "]"; } foreach (arrref() as &$v) { $v = 7; } unset($v); echo "\n";
