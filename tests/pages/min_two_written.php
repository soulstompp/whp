<?php
// `min()` called by its name with two arguments written takes the second of two equal values;
// any other `min()`, and every `max()`, keeps the first.
var_dump(min(0, false), min(false, 0), max(0, false), max(false, 0));
var_dump(min(1, 1.0), min(1.0, 1), max(1, 1.0), max(1.0, 1));
var_dump(min("1", 1), min(1, "1"));
$a = 0;
$b = false;
var_dump(min($a, $b), \min($a, $b));
function pair($x, $y) { return min($x, $y); }
var_dump(pair(0, false), pair(false, 0));
var_dump(min(0, true, false, true), min(5, 0, false), min(0, false, 5), min(false, 0, 5));
var_dump(min([0, false]), min([false, 0]), min([1, 1.0]), max([0, false]));
var_dump(min(...[0, false]), min(0, ...[false]));
$f = 'min';
var_dump($f(0, false), $f(0, false, 5));
var_dump(array_map('min', [0], [false]));
var_dump(min([-9223372036854775807 - 1, -9.2233720368547758E+18]));
var_dump(min(-9223372036854775807 - 1, -9.2233720368547758E+18));
var_dump(min([1, 2, -9.2233720368547758E+18, -9223372036854775807 - 1]));
