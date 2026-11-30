<?php
function seq($a) { $log = []; usort($a, function ($x, $y) use (&$log) { $log[] = "$x:$y"; return $x <=> $y; }); return count($log) . " " . implode(" ", $log) . " => " . implode(",", $a); } // refused here
function perm($n) { $a = []; for ($i = 0; $i < $n; $i++) { $a[] = ($i * 7 + 3) % $n; } return $a; }
echo "1: ", seq([2, 1]), "\n";
echo "2: ", seq([1, 2]), "\n";
echo "3: ", seq([3, 1, 2]), "\n";
echo "4: ", seq([1, 2, 3]), "\n";
echo "5: ", seq([4, 3, 2, 1]), "\n";
echo "6: ", seq([1, 2, 3, 4]), "\n";
echo "7: ", seq([5, 4, 3, 2, 1]), "\n";
echo "8: ", seq([1, 2, 3, 4, 5]), "\n";
echo "9: ", seq([5, 2, 4, 1, 3, 6]), "\n";
echo "10: ", seq(perm(8)), "\n";
echo "11: ", seq(perm(16)), "\n";
echo "12: ", seq(perm(17)), "\n";
echo "13: ", seq(perm(20)), "\n";
echo "14: ", seq(perm(33)), "\n";
echo "15: ", seq([1, 1, 1]), "\n";
echo "16: ", seq([2, 1, 2, 1, 2, 1]), "\n";
echo "17: "; $a = ['x' => 2, 'y' => 1, 'z' => 3]; $log = []; uasort($a, function ($p, $q) use (&$log) { $log[] = "$p:$q"; return $p <=> $q; }); echo implode(" ", $log), "\n";
echo "18: "; $a = ['x' => 2, 'y' => 1, 'z' => 3]; $log = []; uksort($a, function ($p, $q) use (&$log) { $log[] = "$p:$q"; return strcmp($p, $q); }); echo implode(" ", $log), "\n";
