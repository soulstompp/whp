<?php
echo "13: "; $a = [5]; $n = 0; usort($a, function ($x, $y) use (&$n) { $n++; return 0; }); echo $n, "\n";
echo "33: "; $a = [3, 1, 2]; $log = []; usort($a, function ($x, $y) use (&$log) { $log[] = "$x$y"; return $x <=> $y; }); echo implode(" ", $log), "\n"; // refused here
echo "34: "; $a = [5, 2, 4, 1, 3, 6]; $log = []; usort($a, function ($x, $y) use (&$log) { $log[] = "$x$y"; return $x <=> $y; }); echo implode(" ", $log), "\n";
echo "35: "; $a = ['b' => 2, 'a' => 1]; $log = []; uksort($a, function ($x, $y) use (&$log) { $log[] = "$x$y"; return strcmp($x, $y); }); echo implode(" ", $log), "\n";
