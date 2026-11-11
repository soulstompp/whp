<?php
echo "1: "; $a = [1, 2, 3]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($k == 1 && $n < 3) { $a = [7, 8, 9, 10]; } } unset($v); echo "|", implode(",", $a), "\n";
echo "2: "; $a = [1, 2, 3]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($k == 1 && $n < 3) { $a[] = 4; } } unset($v); echo "\n";
echo "3: "; $a = [1, 2, 3]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 2) { $b = $a; $a = $b; } } unset($v); echo "\n";
echo "4: "; $a = [1, 2, 3]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 2) { $a = ['x' => 5, 1 => 6, 'z' => 7]; } } unset($v); echo "\n";
echo "5: "; $a = [1, 2, 3]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 1) { unset($a); $a = [4, 5]; } } unset($v); echo "\n";
echo "8: "; $a = [1, 2, 3, 4]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 2) { unset($a[2]); } } unset($v); echo "\n";
echo "9: "; $a = [1, 2, 3]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 1) { unset($a[1]); $a[1] = 'b'; } } unset($v); echo "\n";
echo "10: "; $a = [1, 2, 3]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 1) { $b = $a; $a[] = 4; } } unset($v); echo "|", implode(",", $b), "\n";
echo "14: "; $a = [1, 2, 3]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 2) { $a = $a; } } unset($v); echo "\n";
echo "17: "; $a = [1, 2, 3]; $n = 0; $c = [9, 9, 9]; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 1) { $a = $c; } } unset($v); echo "|", implode(",", $c), "\n";
