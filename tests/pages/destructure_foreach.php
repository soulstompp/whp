<?php
function j($v) { return var_export($v, true); }
echo "1: "; $rows = [[1, 'a'], [2, 'b']]; foreach ($rows as [$id, $name]) echo $id, $name; echo "\n";
echo "2: "; $rows = [['id' => 1, 'n' => 'a'], ['id' => 2, 'n' => 'b']]; foreach ($rows as ['id' => $id]) echo $id; echo "\n";
echo "3: "; $rows = ['x' => [1, 'a'], 'y' => [2, 'b']]; foreach ($rows as $k => [$id, $name]) echo $k, $id, $name; echo "\n";
echo "4: "; $rows = [[1, 'a'], [2, 'b']]; foreach ($rows as list($id, $name)) echo $id, $name; echo "\n";
echo "5: "; $rows = [[1, 'a'], [2, 'b']]; foreach ($rows as [&$id, $name]) { $id *= 10; } echo j($rows), "\n";
echo "6: "; $rows = [['id' => 1], ['id' => 2]]; foreach ($rows as ['id' => &$id]) { $id++; } echo j($rows), "\n";
echo "7: "; $rows = [[1, [2, 3]], [4, [5, 6]]]; foreach ($rows as [$a, [$b, $c]]) echo $a, $b, $c; echo "\n";
echo "8: "; $rows = [[1, 'a'], [2, 'b']]; foreach ($rows as [, $name]) echo $name; echo "\n";
echo "9: "; $rows = [[1, 'a'], [2, 'b']]; foreach ($rows as [$id, $name]) {} echo $id, $name, "\n";
echo "10: "; $rows = [[], []]; foreach ($rows as [0 => &$a, 'k' => &$b]) {} echo j($rows), "\n";
echo "11: "; $rows = [[1, 2]]; foreach ($rows as [$a, $a]) echo $a; echo "\n";
echo "12: "; $rows = [[1, 'a'], [2, 'b']]; foreach ($rows as $k => [&$id, &$name]) { $name = strtoupper($name); } echo j($rows), "\n";
echo "13: "; $rows = [[1], [2]]; foreach ($rows as [&$v]) {} $v = 'z'; echo j($rows), "\n";
echo "14: "; $rows = [[1], [2]]; foreach ($rows as [$v]) { $rows[] = [9]; } echo count($rows), $v, "\n";
echo "15: "; $rows = [[1], [2]]; foreach ($rows as [&$v]) { if (count($rows) < 4) $rows[] = [9]; } echo j($rows), "\n";
echo "17: "; $p = []; foreach ([[1, 2], [3, 4]] as [$p[], $p[]]) {} echo j($p), "\n";
echo "18: "; foreach ([[1, 2]] as $k => [$k, $v]) echo $k, $v; echo "\n";
echo "19: "; foreach ([['a' => 1, 'b' => 2]] as ['b' => $b, 'a' => $a]) echo $a, $b; echo "\n";
echo "20: "; $rows = [[1, 2]]; foreach ($rows as [$a, $b]) { [$a, $b] = [$b, $a]; } echo $a, $b, j($rows), "\n";
echo "22: "; $rows = [[1, 'a']]; $ref = &$rows; foreach ($ref as [&$id]) { $id = 0; } echo j($rows), "\n";
echo "23: "; foreach (['a' => 'b'] as $k => $k) echo $k; echo "\n";
