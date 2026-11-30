<?php
// Wave 10c: merges and replacements, flat and recursive, with nested and referenced elements.
echo "-- array_merge\n";
var_dump(array_merge(), array_merge([3 => 'x', 1 => 'y']), array_merge(['a' => 1, 5 => 2, '7' => 3], ['a' => 4, 9 => 5, 'b' => 6], [-3 => 7, 'a' => [8]]));
var_dump(array_merge([], []), array_merge(['a' => 1], [], ['a' => null]));
echo "-- array_replace\n";
var_dump(array_replace(['a' => 1, 5 => 2], ['a' => 3, 6 => 4], [5 => 9]), array_replace([1]), array_replace([5 => 'x'], [], [-1 => 'y']));
echo "-- array_merge_recursive\n";
var_dump(array_merge_recursive(['a' => 1, 'b' => [1, 'k' => 2], 5 => 3], ['a' => 2, 'b' => [3, 'k' => 4], 5 => 4], ['a' => [5], 'b' => 'z']));
var_dump(array_merge_recursive(['a' => ['x' => 1]], ['a' => ['x' => ['y']]]), array_merge_recursive(['a' => null], ['a' => null]), array_merge_recursive(['a' => []], ['a' => 1]), array_merge_recursive(['a' => 1], ['a' => []]));
var_dump(array_merge_recursive([3 => 'x']), array_merge_recursive(), array_merge_recursive(['a' => ['b' => ['c' => 1]]], ['a' => ['b' => ['c' => 2, 'd' => 3]]], ['a' => ['b' => 4]]));
var_dump(array_merge_recursive(['k' => 'v'], ['k' => ['k' => 'w']]));
echo "-- array_replace_recursive\n";
var_dump(array_replace_recursive(['a' => [1, 2, 'k' => [3]], 'b' => 1], ['a' => [9, 'k' => 'x'], 'b' => [1]]), array_replace_recursive(['a' => [1, 2]], ['a' => 1]));
var_dump(array_replace_recursive(['a' => ['b' => ['c' => 1, 'd' => 2]]], ['a' => ['b' => ['c' => 3]]], ['a' => ['b' => ['e' => 4]]]), array_replace_recursive([1, [2, 3]], [1 => [1 => 9]]));
echo "-- references\n";
$x = 1; $a = ['x' => &$x, 'y' => 2];
$r = [array_merge($a), array_merge([], $a), array_merge_recursive($a), array_replace($a), array_replace_recursive([], $a)];
$x = 5; var_dump($r);
$x = 1; $a = ['a' => &$x]; var_dump(array_replace($a, ['a' => 5]), array_merge($a, ['a' => 5]), $x);
$x = [1]; $a = ['a' => &$x]; var_dump(array_replace_recursive($a, ['a' => [5]]), array_merge_recursive($a, ['a' => [5]]), $x);
$x = 1; $a = ['a' => &$x]; var_dump(array_merge_recursive($a, ['a' => 5]), $x);
$y = 5; var_dump(array_merge_recursive(['a' => 1], ['a' => &$y]), array_merge_recursive(['a' => [1]], ['a' => [&$y]]), array_merge_recursive(['a' => [&$y]], ['a' => [2]]));
$y = 5; var_dump(array_replace_recursive(['a' => [&$y]], ['a' => [1 => 2]]), array_replace_recursive(['a' => [1]], ['a' => [&$y]]));
$o = new stdClass; $m = array_merge([$o], ['k' => $o]); $m[0]->p = 1; var_dump($m);
