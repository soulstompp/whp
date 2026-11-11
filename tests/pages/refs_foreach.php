<?php
echo "1: "; $a = [1, 2, 3]; foreach ($a as &$v) { $v *= 2; } unset($v); echo implode(",", $a), "\n";
echo "2: "; $a = [1, 2, 3]; foreach ($a as &$v) {} foreach ($a as $v) {} echo implode(",", $a), "\n";
echo "3: "; $a = ['x' => 1, 'y' => 2]; foreach ($a as $k => &$v) { $v = $k . $v; } unset($v); echo implode(",", $a), "\n";
echo "4: "; $a = [1, 2]; foreach ($a as &$v) { if ($v < 4) { $a[] = $v + 2; } } unset($v); echo implode(",", $a), "\n";
echo "5: "; $a = [1, 2]; foreach ($a as $v) { if ($v < 4) { $a[] = $v + 2; } } echo implode(",", $a), "\n";
echo "6: "; foreach ([1, 2] as &$v) { $v++; echo $v; } unset($v); echo "\n";
echo "7: "; $a = ['k' => [1, 2]]; foreach ($a['k'] as &$v) { $v = -$v; } unset($v); echo implode(",", $a['k']), "\n";
echo "8: "; $a = [1, 2, 3]; $b = $a; foreach ($a as &$v) { $v = 0; } unset($v); echo implode(",", $a), implode(",", $b), "\n";
echo "9: "; $a = [1, 2, 3]; foreach ($a as &$v) { unset($a[1]); echo $v; } unset($v); echo "\n";
echo "11: "; $m = [[1, 2], [3]]; foreach ($m as &$row) { foreach ($row as &$c) { $c *= 10; } unset($c); } unset($row); echo $m[0][1], $m[1][0], "\n";
echo "12: "; $a = [1, 2]; foreach ($a as &$v) {} $v = 9; echo implode(",", $a), "\n";
echo "14: "; $a = [1, 2, 3]; foreach ($a as &$v) { if ($v == 2) { break; } } $v = 0; echo implode(",", $a), "\n";
echo "15: "; $e = []; foreach ($e as &$v) { echo "never"; } echo "empty\n";
echo "16: "; $a = [3 => 'a', 1 => 'b']; foreach ($a as $k => &$v) { echo $k, $v; } unset($v); echo "\n";
echo "18: "; $a = [1, 2, 3]; foreach ($a as &$v) { $v = $v * 2; $b = $a; } unset($v); echo implode(",", $b), "\n";
echo "19: "; $a = [1]; foreach ($a as &$v) { $a[] = 2; if (count($a) > 4) { break; } } unset($v); echo count($a), "\n";
