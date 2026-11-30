<?php
// One `use function` brings the Whp\ functions in; the old names give way to them only where they
// are imported, and a string or a fully qualified name still reaches the built-in.
require __DIR__ . '/../../php/whp.php';
require __DIR__ . '/../../php/whp.php';
require_once __DIR__ . '/../../php/whp.php';
function before() { return array_map(fn($x) => $x, (function () { yield 1; })()); }
use function Whp\{array_map, array_filter, map, filter, take};

function gen() { yield 'a' => 1; yield 'b' => 2; }
try {
    before();
} catch (TypeError $e) {
    echo "above the use: ", $e->getMessage(), "\n";
}
try {
    call_user_func('array_map', fn($x) => $x, gen());
} catch (TypeError $e) {
    echo "string: ", $e->getMessage(), "\n";
}
try {
    \array_map(fn($x) => $x, gen());
} catch (TypeError $e) {
    echo "qualified: ", $e->getMessage(), "\n";
}
try {
    \array_filter(gen());
} catch (TypeError $e) {
    echo "qualified filter: ", $e->getMessage(), "\n";
}
$f = array_map(...);
foreach ($f(fn($x) => $x * 10, gen()) as $k => $v) {
    echo "fcc: $k=$v\n";
}
foreach (call_user_func('Whp\array_map', fn($x) => $x + 1, gen()) as $k => $v) {
    echo "by its name: $k=$v\n";
}
foreach (call_user_func_array('Whp\filter', [fn($x) => $x > 1])(gen()) as $k => $v) {
    echo "filter by its name: $k=$v\n";
}
var_dump(function_exists('Whp\map'), function_exists('whp\MAP'), function_exists('\Whp\take'), function_exists('Whp\nothing'));
var_dump(is_callable('Whp\filter'), is_callable('WHP\ARRAY_MAP'), is_callable('Whp\array_filter'));
var_dump(function_exists('array_map'));
