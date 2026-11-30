<?php
// Wave 10c: the unique values under each flag, and the product.
echo "-- array_unique\n";
var_dump(array_unique(['a' => 1, 'b' => '1', 2, 3.0, '3', null, '', false, true, 1.5, '1.5', 'x', 'X', 0.1 + 0.2, '0.3']));
var_dump(array_unique([3, '3', 3.0, '3.0', ' 3', '03', 'a'], SORT_STRING), array_unique([3, '3', 3.0, '3.0', ' 3', '03', '3 '], SORT_REGULAR), array_unique([3, '3', 3.0, '3.0', ' 3', '03', 'a'], SORT_NUMERIC));
$s1 = ['1e1', '10', ' 10', '010', '10 ', '2', '02', '2.0', '1e1'];
$s2 = ['a', 'A', 'a1', 'A1', 'b', 'B', 'a', 'é', 'É', "\xe9"];
foreach ([0, 1, 2, 3, 4, 5, 7, 8, 9, 10, 11, 12, 13, 15, 16, -1, 99, PHP_INT_MIN, PHP_INT_MAX] as $f) { echo $f, ': '; var_dump(array_unique($s1, $f), array_unique($s2, $f)); }
var_dump(array_unique(['1a', 1, ' 1', '1 ', 'a', 0, null, false, true, 1.0, [], [0]], SORT_NUMERIC));
var_dump(array_unique([9007199254740993, 9007199254740992, 9007199254740992.0], SORT_NUMERIC), array_unique([9007199254740993, 9007199254740992]));
var_dump(array_unique([null, '', false, 0, '0'], SORT_STRING), array_unique([5 => 1, 6 => 2]), array_unique([5 => [1]]), array_unique([new stdClass]), array_unique([]));
var_dump(array_unique(['b', 'a', 'B', 'a', 'b'], SORT_REGULAR), array_unique([2.5, -0.0, 0.0, 2.5, 1e100], SORT_REGULAR), array_unique([true, false, true]), array_unique([[1, 2], [1, 2], [2, 1], [1]], SORT_REGULAR));
$x = 1; $r = array_unique(['p' => &$x, 'q' => 1, 'r' => 2]); $x = 5; var_dump($r);
echo "-- array_product\n";
var_dump(array_product([]), array_product([2, '3', 1.5, true]), array_product([2, null]), array_product([PHP_INT_MAX, 2]), array_product(['2', '2']), array_product(['2.0', 2]), array_product([' 2', '2 ']));
var_dump(array_product([-0.0, 1]), array_product([0, -1.0]), array_product([PHP_INT_MIN, -1]), array_product([PHP_INT_MIN, 1]), array_product([3037000499, 3037000499]), array_product([3037000500, 3037000500]), array_product(['1e3', 2]), array_product([INF, 0]));
$a = ['x' => '10', 'y' => 10, 'z' => '1e1', 5 => 10.0, 6 => ' 10', 7 => '010'];
foreach ([SORT_REGULAR, SORT_NUMERIC, SORT_STRING, SORT_LOCALE_STRING] as $f) echo json_encode(array_unique($a, $f)), "\n";
$b = [3 => 'b', 1 => 'a', 2 => 'b', 0 => 'a'];
foreach ([SORT_REGULAR, SORT_STRING, SORT_STRING | SORT_FLAG_CASE] as $f) echo json_encode(array_unique($b, $f)), "\n";
