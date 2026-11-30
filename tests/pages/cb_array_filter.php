<?php
function show($a) { echo json_encode($a), "\n"; }
echo "1: "; show(array_filter([1, 0, 2, null, 3, '', '0', 'a', [], false]));
echo "2: "; var_dump(array_filter([0 => 'a', 1 => '', 2 => 'b']));
echo "3: "; show(array_filter([1, 2, 3, 4], fn($v) => $v % 2 == 0));
echo "4: "; show(array_filter(['a' => 1, 'b' => 2, 'c' => 3], fn($k) => $k != 'b', ARRAY_FILTER_USE_KEY));
echo "5: "; show(array_filter(['a' => 1, 'b' => 2, 'c' => 3], fn($v, $k) => $v > 1 && $k != 'c', ARRAY_FILTER_USE_BOTH));
echo "6: "; show(array_values(array_filter([5, 0, 6])));
echo "7: "; show(array_filter([]));
echo "8: "; show(array_filter([1, 2, 3], fn($v) => $v > 1, 0));
echo "9: "; show(array_filter([1, 2], fn($v) => "0"));
echo "10: "; show(array_filter([1, 2], fn($v) => "0.0"));
echo "11: "; show(array_filter([1, 2], fn($v) => [0]));
echo "12: "; var_dump(ARRAY_FILTER_USE_KEY, ARRAY_FILTER_USE_BOTH);
echo "13: "; show(array_filter(['x' => 0.0, 'y' => -0.0, 'z' => 0.1]));
echo "14: "; show(array_filter([1, 2, 3], null));
echo "15: "; $seen = []; array_filter([10, 20], function ($v) use (&$seen) { $seen[] = $v; return true; }); show($seen);
echo "16: "; show(array_filter([1, 2], 'is_int'));
echo "17: "; show(array_filter(['a', 'b'], fn($a, $b = 'd') => $b == 'd'));
echo "18: "; show(array_filter([3 => 'x', 1 => 'y'], fn($v) => true));
