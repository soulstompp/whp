<?php
function j($v) { return var_export($v, true); }
echo "1: "; $a = []; [$a[0], $a[1]] = [1, 2]; echo j($a), "\n";
echo "2: "; $a = []; [$a['x'], $a['y']] = [1, 2]; echo j($a), "\n";
echo "3: "; $a = []; [$a[], $a[]] = [1, 2]; echo j($a), "\n";
echo "4: "; [$GLOBALS['g1'], $GLOBALS['g2']] = [1, 2]; echo $g1, $g2, "\n";
echo "5: "; function f5() { [$GLOBALS['g5']] = [5]; } f5(); echo $g5, "\n";
echo "6: "; function f6() { static $c = 0, $d = 0; [$c, $d] = [$c + 1, $d + 2]; return "$c$d"; } f6(); echo f6(), "\n";
echo "9: "; $a = []; [$a['p']['q']] = [1]; echo j($a), "\n";
echo "10: "; list($a[0], $a[1]) = [1, 2]; echo $a[0], $a[1], "\n";
echo "15: "; $g15 = 0; function f15() { global $g15; [$g15] = [15]; } f15(); echo $g15, "\n";
echo "17: "; $s = 'abc'; [$s[0], $s[2]] = ['x', 'z']; echo $s, "\n";
echo "18: "; [$undef18[0]] = [1]; echo j($undef18), "\n";
echo "19: "; $a = [1, 2]; [$a[0], $a] = [5, 6]; echo j($a), "\n";
echo "20: "; $a = 0; [$a, $a[0]] = [[1], 7]; echo j($a), "\n";
echo "22: "; function f22() { static $s; [$s[]] = ['x']; return count($s); } f22(); echo f22(), "\n";
echo "23: "; function f23() { [$GLOBALS['g23']['k']] = [23]; } f23(); echo j($g23), "\n";
