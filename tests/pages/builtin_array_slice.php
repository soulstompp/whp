<?php
function s($x) { if (gettype($x) === 'array') { $o = []; foreach ($x as $k => $y) { $o[] = var_export($k, true) . "=>" . s($y); } return "[" . implode(",", $o) . "]"; } return var_export($x, true); }
$l = ['a', 'b', 'c', 'd'];
$m = [5 => 'a', 'x' => 'b', 9 => 'c', 'y' => 'd'];
echo "1: ", s(array_slice($l, 1)), " ", s(array_slice($l, 1, 2)), " ", s(array_slice($l, 0)), " ", s(array_slice($l, 0, null)), "\n";
echo "2: ", s(array_slice($l, -1)), " ", s(array_slice($l, -3, 2)), " ", s(array_slice($l, 1, -1)), " ", s(array_slice($l, -2, -1)), "\n";
echo "3: ", s(array_slice($l, 4)), " ", s(array_slice($l, 10)), " ", s(array_slice($l, -10)), " ", s(array_slice($l, -10, 1)), "\n";
echo "4: ", s(array_slice($l, 0, 0)), " ", s(array_slice($l, 1, -3)), " ", s(array_slice($l, 1, -10)), " ", s(array_slice($l, 0, 10)), "\n";
echo "5: ", s(array_slice($l, 1, 2, true)), " ", s(array_slice($l, -2, null, true)), " ", s(array_slice($l, 1, null, false)), "\n";
echo "6: ", s(array_slice($m, 0)), " ", s(array_slice($m, 1, 2)), " ", s(array_slice($m, 1, 2, true)), "\n";
echo "7: ", s(array_slice([], 0)), " ", s(array_slice([], -1, 1)), " ", s(array_slice([3 => 'x'], 0)), " ", s(array_slice([3 => 'x'], 0, 1, true)), "\n";
echo "8: ", s(array_slice($l, PHP_INT_MAX)), " ", s(array_slice($l, PHP_INT_MIN)), " ", s(array_slice($l, 0, PHP_INT_MIN)), " ", s(array_slice($l, 1, PHP_INT_MAX)), "\n";
echo "9: ", s(array_slice(['1' => 'a', '2' => 'b'], 0)), " ", s(array_slice([-5 => 'a', -2 => 'b'], 0)), " ", s(array_slice([-5 => 'a', -2 => 'b'], 0, null, true)), "\n";
echo "10: ", s(array_slice($l, "1", "2")), " ", s(array_slice($l, true, 1)), " ", s(array_slice($l, 1, 1, 1)), " ", s(array_slice($l, 1, 1, "")), "\n";
echo "12: "; $a = [1, 2, 3]; $r = &$a[1]; $b = array_slice($a, 0); $b[1] = 9; echo s($a), " ", s($b), "\n";
echo "13: ", s(array_slice([[1, 2], [3]], 1)), " ", s(array_slice($l, 3, 1)), " ", s(array_slice($l, -4, 4)), "\n";
