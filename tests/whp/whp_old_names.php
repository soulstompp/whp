<?php
// Whp\array_map() and Whp\array_filter(): the built-in's answer wherever the built-in gives one,
// lazy only over an iterable that is not an array.
require_once __DIR__ . '/../../php/whp.php';
use function Whp\{array_map, array_filter};

function gen() { echo "[gen begins]"; yield 'a' => 1; echo "[gen 2]"; yield 'b' => 2; echo "[gen 3]"; yield 'c' => 0; }
var_dump(array_map(fn($x) => $x * 2, ['a' => 1, 'b' => 2]));
var_dump(array_map(null, [1, 2], ['x', 'y']));
var_dump(array_map(null, ['k' => 1]));
var_dump(array_map(fn($a, $b) => $a . $b, [1, 2, 3], ['p']));
var_dump(array_filter([1, 0, 2, null, 3]));
var_dump(array_filter(['a' => 1, 'b' => 2, 'c' => 3], fn($k) => $k != 'b', ARRAY_FILTER_USE_KEY));
var_dump(array_filter(['a' => 1, 'b' => 2], fn($v, $k) => $v > 1 || $k == 'a', ARRAY_FILTER_USE_BOTH));
var_dump(array_map('strtoupper', []));
$lazy = array_map(fn($x) => $x * 10, gen());
echo "made\n";
var_dump($lazy instanceof Generator);
foreach ($lazy as $k => $v) {
    echo " $k=$v\n";
}
foreach (array_filter(gen()) as $k => $v) {
    echo " $k=$v\n";
}
foreach (array_filter(gen(), fn($v) => $v != 2) as $k => $v) {
    echo " $k=$v\n";
}
foreach (array_filter(gen(), fn($k) => $k != 'a', ARRAY_FILTER_USE_KEY) as $k => $v) {
    echo " $k=$v\n";
}
foreach (array_filter(gen(), fn($v, $k) => "$k$v" != 'b2', ARRAY_FILTER_USE_BOTH) as $k => $v) {
    echo " $k=$v\n";
}
var_dump(iterator_to_array(array_map('strval', gen())));
var_dump(\array_map(fn($x) => $x, ['plain' => 1]));
