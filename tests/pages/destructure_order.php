<?php
function j($v) { return var_export($v, true); }
function r() { echo "R"; return [1, 2]; }
function k($n) { echo "k$n"; return $n; }
function p($n) { echo "p$n"; return $n; }
echo "1: "; [$a, $b] = r(); echo $a, $b, "\n";
echo "2: "; [$a, $a] = [1, 2]; echo $a, "\n";
echo "3: "; $a = []; [$a[0], $a[1]] = [1, 2]; echo j($a), "\n";
echo "4: "; $a = 1; $b = 2; [$a, $b] = [$b, $a]; echo $a, $b, "\n";
echo "5: "; $x = [1, 2]; [$x[1], $x[0]] = $x; echo j($x), "\n";
echo "6: "; $a = [1, 2]; [$b, $a] = $a; echo j($a), j($b), "\n";
echo "7: "; $a = [1, 2]; [$a, $b] = $a; echo j($a), j($b), "\n";
echo "8: "; [k(1) => $a, k(0) => $b] = [5, 6]; echo " ", $a, $b, "\n";
echo "9: "; $i = 0; $p = []; [$p[$i++], $p[$i++]] = ['a', 'b']; echo j($p), "\n";
echo "12: "; $q = []; [$q[p('a')], $q[p('b')]] = r(); echo " ", j($q), "\n";
echo "13: "; $k = 'a'; ['a' => $k, $k => $v] = ['a' => 'b', 'b' => 'B']; echo $k, $v, "\n";
echo "15: "; $a = 1; $b = 2; $c = 3; [$a, $b, $c] = [$c, $a, $b]; echo $a, $b, $c, "\n";
echo "16: "; $a = [1, 2]; [$a[1], $a[0]] = $a; echo j($a), "\n";
echo "19: "; $a = [[1, 2], 3]; [[$a, $b], $c] = $a; echo j($a), $b, $c, "\n";
echo "20: "; $a = [[1, 2], 3]; [$c, [$a, $b]] = [$a[1], $a[0]]; echo j($a), $b, $c, "\n";
echo "21: "; $x = [1, 2]; [$x[0], $y] = $x; echo j($x), $y, "\n";
echo "22: "; $x = ['a' => 1, 'b' => 2]; ['b' => $x['a'], 'a' => $x['b']] = $x; echo j($x), "\n";
echo "24: "; $i = 0; [$m[$i], $m[$i]] = [$i++, $i++]; echo j($m), $i, "\n";
echo "25: "; $n = [0, 1]; [$n[k(0)], $n[k(1)]] = [k(9), k(8)]; echo " ", j($n), "\n";
echo "26: "; $b = []; [$a, $b[$a]] = [5, 'x']; echo j($b), "\n";
