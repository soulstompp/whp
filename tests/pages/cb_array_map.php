<?php
function show($a) { echo json_encode($a), "\n"; }
echo "1: "; show(array_map(fn($x) => $x * 2, [1, 2, 3]));
echo "2: "; show(array_map(fn($x) => $x * 2, ['a' => 1, 'b' => 2]));
echo "3: "; show(array_map(fn($x) => $x, [3 => 'p', 1 => 'q']));
echo "4: "; show(array_map(fn($x, $y) => $x . $y, ['a' => 1, 'b' => 2], ['c' => 3, 'd' => 4]));
echo "5: "; show(array_map(fn($x, $y) => [$x, $y], [1, 2, 3], ['a']));
echo "6: "; show(array_map(null, [1, 2], ['a', 'b']));
echo "7: "; show(array_map(null, ['k' => 1, 'j' => 2]));
echo "8: "; show(array_map(null, [1, 2], ['a']));
echo "9: "; show(array_map(fn($x) => $x, []));
echo "10: "; show(array_map(fn($x, $y) => $x, [], []));
echo "11: "; show(array_map('strtoupper', ['x' => 'a', 'y' => 'b']));
echo "12: "; show(array_map(fn(...$a) => count($a), [1], [2], [3]));
echo "13: "; show(array_map(null, [1], [2], [3]));
echo "14: "; $n = 0; array_map(function ($x) use (&$n) { $n += $x; }, [1, 2, 3]); echo $n, "\n";
echo "15: "; show(array_map(fn($x) => $x, [5 => 'a', 'k' => 'b', 0 => 'c']));
echo "16: "; show(array_map(fn($x, $y) => "$x$y", [5 => 'a'], [9 => 'b']));
echo "17: "; var_dump(array_map(fn($x) => null, [1, 2]));
echo "18: "; show(array_map(null, []));
echo "19: "; show(array_map(fn($x) => $x, ['1' => 'a', '01' => 'b']));
echo "20: "; $a = [1, 2]; array_map(function ($x) use (&$a) { $a[] = $x; }, $a); echo count($a), "\n";
echo "21: "; show(array_map(null, [1, 2], []));
echo "22: "; show(array_map(fn($x) => $x * 10, array_filter([1, 0, 2])));
echo "23: "; show(array_map(strrev(...), ['ab', 'cd']));
echo "24: "; $x = 1; $a = [&$x]; $b = array_map(fn($v) => $v + 1, $a); echo $x, $b[0], "\n";
