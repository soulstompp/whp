<?php
// Wave 10c: the differences and intersections, by value, by key and value, by key.
$a = ['a' => 1, 'b' => '1', 2, 3.0, '3', null, '', false, true, 1.5, '1.5', 0.1 + 0.2, '0.3', -0.0, '-0', "\0", 'x' => 'é'];
echo "-- array_diff\n";
var_dump(array_diff($a, [1, '']), array_diff($a, ['3'], [true, '1.5']), array_diff($a), array_diff([], [[1]]), array_diff([1, 2], []));
var_dump(array_diff([1, 2, 3, 2], [2]), array_diff(['k' => 'v'], ['v']), array_diff([1e20, '1.0E+20', 100000000000000000000], ['1.0E+20']));
echo "-- array_intersect\n";
var_dump(array_intersect($a, [1, '', '3']), array_intersect($a), array_intersect([1, 2, 3, 2], [2, 3], [3, 2]), array_intersect([[1]], []), array_intersect([], [[1]]), array_intersect([1, 2], []));
var_dump(array_intersect(['x' => null, 'y' => false, 'z' => 0], ['']));
echo "-- array_diff_assoc, array_intersect_assoc\n";
$b = ['a' => 1, 0 => 2, 1 => 3, 'x' => '1', 'y' => [1], 'z' => 1.0];
var_dump(array_diff_assoc($b, ['a' => '1', '0' => '2', 1 => 4, 'x' => 1.0, 'z' => '1']), array_diff_assoc($b, ['a' => 2], ['a' => 1]), array_diff_assoc($b), array_diff_assoc([[1]], []));
var_dump(array_intersect_assoc($b, ['a' => '1', '0' => '2', 1 => 4, 'x' => 1.0, 'z' => '1']), array_intersect_assoc([1, 2], [0 => 3, 1 => 3], [1 => [1]]), array_intersect_assoc([[1]], [1 => [1]]), array_intersect_assoc($b));
var_dump(array_diff_assoc([1, 2], [0 => 1, 1 => 2], [1 => [1]]));
echo "-- array_diff_key, array_intersect_key\n";
$c = ['a' => [1], 0 => new stdClass, 1 => 3, '2' => 4, 'b' => null];
var_dump(array_diff_key($c, ['a' => 9, '1' => 9]), array_diff_key($c, [], ['b' => 0], [2 => 0]), array_intersect_key($c, ['a' => 9, '1' => 9, 'b' => 1]), array_intersect_key($c, ['a' => 1, 'b' => 1], ['b' => 1]), array_intersect_key($c));
echo "-- references\n";
$x = 1; $d = ['x' => &$x, 'y' => 2];
$r1 = array_diff($d, [9]); $r2 = array_intersect_key($d, $d); $r3 = array_diff_assoc($d, [9]); $x = 5; var_dump($r1, $r2, $r3);
