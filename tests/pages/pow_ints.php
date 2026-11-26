<?php
// `**` and `**=` on ints whose powers overflow, and ints with floats: PHP's answers.
echo "1: "; var_dump(3 ** 100, (-2) ** PHP_INT_MAX, 1 ** PHP_INT_MAX);
echo "2: "; var_dump((-1) ** PHP_INT_MAX, (-1) ** (PHP_INT_MAX - 1), (-1) ** PHP_INT_MIN, 1 ** PHP_INT_MIN, 2 ** PHP_INT_MIN);
echo "3: "; var_dump(2 ** 62, 2 ** 63, 2 ** 64, (-2) ** 63, (-2) ** 64, (-2) ** 62);
echo "4: "; var_dump(3037000499 ** 2, 3037000500 ** 2, (-3037000500) ** 2, 3037000499 ** 3);
echo "5: "; var_dump(PHP_INT_MAX ** 1, PHP_INT_MAX ** 2, PHP_INT_MIN ** 1, PHP_INT_MIN ** 2, PHP_INT_MIN ** 3);
echo "6: "; var_dump(7 ** 20, 7 ** 22, 7 ** 23, 10 ** 18, 10 ** 19, (-10) ** 19, 1000 ** 7);
echo "7: "; var_dump(3 ** 39, 3 ** 40, 3 ** 41, (-3) ** 39, (-3) ** 41, 3 ** 63, 3 ** 64);
echo "8: "; var_dump(2 ** -1, 2 ** -2, (-2) ** -3, 10 ** -1, 3 ** -100, PHP_INT_MAX ** -1);
echo "9: "; var_dump(2 ** 0.5, 2.0 ** 63, 2 ** 63.0, (-8) ** (1/3), 0.5 ** PHP_INT_MAX, 1.0 ** PHP_INT_MAX);
echo "10: "; var_dump(0 ** 0, 0 ** 5, 0.0 ** 0, (-0.0) ** 3, (-0.0) ** 2, 0 ** PHP_INT_MAX);
echo "11: "; var_dump("3" ** 100, "2" ** "63", 3 ** "40", "1.5" ** 2, true ** 5, null ** 0);
$x = 3; $x **= 100; echo "12: "; var_dump($x);
$x = -2; $x **= PHP_INT_MAX; echo "13: "; var_dump($x);
$x = 1; $x **= PHP_INT_MAX; echo "14: "; var_dump($x);
$x = 2; $x **= 62; $y = $x; $y **= 1; echo "15: "; var_dump($x, $y);
$a = [5]; $a[0] **= 30; echo "16: "; var_dump($a[0]);
$x = 3; for ($i = 0; $i < 3; $i++) { $x **= 2; } echo "17: "; var_dump($x, 2 ** 3 ** 2, -2 ** 2, (-2) ** 2);
echo "18: ", 3 ** 100, " ", (-2) ** PHP_INT_MAX, " ", 1 ** PHP_INT_MAX, " ", 3 ** 40, "\n";
var_export([3 ** 100, 5 ** 27, 5 ** 28, (-5) ** 27, 6 ** 24, 6 ** 25, 11 ** 18, 11 ** 19]);
echo "\n";
