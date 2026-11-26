<?php
// $GLOBALS dumped whole at the top, with one variable of the page's own, and its count in a function.
// The request's time differs from run to run: each of its two keys holds a check of it instead.
$t = $_SERVER['REQUEST_TIME'];
$f = $_SERVER['REQUEST_TIME_FLOAT'];
$_SERVER['REQUEST_TIME_FLOAT'] = is_float($f) && $t === (int) $f;
$_SERVER['REQUEST_TIME'] = is_int($t) && $f - $t < 1;
unset($t, $f);
$mine = 'x';
var_dump($GLOBALS);
function f() { var_dump(count($GLOBALS)); }
f();
