<?php
function v($x) { return var_export($x, true); }
echo "1: ", v(array_sum([])), " ", v(array_sum([1, 2, 3])), " ", v(array_sum([1.5, 2])), " ", v(array_sum([0.1, 0.2])), " ", v(array_sum([1.0])), "\n";
echo "2: ", v(array_sum([PHP_INT_MAX, 1])), " ", v(array_sum([PHP_INT_MAX, 1, -1])), " ", v(array_sum([PHP_INT_MIN, -1])), " ", v(array_sum([PHP_INT_MAX, -PHP_INT_MAX])), "\n";
echo "3: ", v(array_sum(["1", "2"])), " ", v(array_sum(["1.5", 1])), " ", v(array_sum([" 2", "3 "])), " ", v(array_sum(["1e3"])), " ", v(array_sum(["010", "1."])), "\n";
echo "4: ", v(array_sum([true, true])), " ", v(array_sum([false])), " ", v(array_sum([null])), " ", v(array_sum([null, 1])), " ", v(array_sum([true, 1.5])), "\n";
echo "5: ", v(array_sum(['a' => 1, 'b' => 2])), " ", v(array_sum([5 => 1, -3 => 2])), " ", v(array_sum([1, -1])), " ", v(array_sum([-0.0])), " ", v(array_sum([0.0, -0.0])), "\n";
echo "6: ", v(array_sum([INF, 1])), " ", v(array_sum([INF, -INF])), " ", v(array_sum([NAN])), " ", v(array_sum([1e308, 1e308])), "\n";
echo "7: ", v(array_sum(["0", "0"])), " ", v(array_sum(["1", 1.0])), " ", v(array_sum(["9223372036854775807", "1"])), " ", v(array_sum([" 1 "])), "\n";
echo "8: ", v(array_sum([10, 20, 30, 40])), " ", v(array_sum([0.1, 0.2, 0.3])), " ", v(array_sum([1, 2.0])), "\n";
