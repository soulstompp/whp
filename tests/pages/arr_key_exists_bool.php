<?php
// array_key_exists and key_exists given a bool key, read as its int.
$arrays = [[0 => 'a'], [1 => 'b'], ['1' => 'c'], [0 => 'a', 1 => 'b'], [], ['a' => 1, '' => 2], [-1 => 1, 2 => 2], ['0' => null, '1' => false]];
foreach ($arrays as $i => $a) {
    echo $i, ':';
    foreach ([true, false] as $k) {
        var_dump(array_key_exists($k, $a), key_exists($k, $a));
    }
}
$a = [1 => 'x'];
var_dump(array_key_exists(key: true, array: $a), array_key_exists(array: $a, key: false));
var_dump(array_key_exists(1 === 1, $a), array_key_exists(!$a, $a), array_key_exists((bool) 'x', $a));
$h = [0 => 1, 1 => 2]; unset($h[1]);
var_dump(array_key_exists(true, $h), array_key_exists(false, $h));
$h[true] = 3;
var_dump(array_key_exists(true, $h), array_key_exists(1, $h), array_key_exists('1', $h), $h);
function has(bool $k, array $a): bool { return array_key_exists($k, $a); }
var_dump(has(true, [1 => 0]), has(false, [1 => 0]));
