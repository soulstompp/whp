<?php
// `array_filter()` keeps an element that is a reference another holds as that reference; one
// held only by the array is copied as its value.
$x = 1;
$y = 2;
$a = [&$x, &$y, 3, 'k' => [4]];
unset($y);
$f = array_filter($a);
var_dump($f);
$f[0] = 10;
var_dump($x, $a);
var_dump(array_filter($a, fn($v) => $v > 1));
var_dump(array_filter($a, fn($k) => $k !== 1, ARRAY_FILTER_USE_KEY));
var_dump(array_filter($a, fn($v, $k) => $k === 0, ARRAY_FILTER_USE_BOTH));
$v1 = [1, 2, 8];
$v2 = [5, 6, 4];
$in = [&$v1, 10, &$v2, 'value'];
var_dump(array_filter($in, fn($v) => $v > 5));
