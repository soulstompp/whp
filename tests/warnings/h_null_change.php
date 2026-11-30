<?php
// A handler changing the variable a null came from, or a variable the built-in takes by
// reference: the argument was taken before, and the reference is read as the built-in runs.
$x = null;
$arr = [3, 1, 2];
function h($n, $s, $f, $l) { global $x, $arr; echo "h $s\n"; $x = "abc"; $arr = [9, 8]; return true; }
set_error_handler('h');
var_dump(strlen($x));
var_dump($x);
$x = null;
var_dump(sort($arr, null), $arr);
$y = null;
function g($n, $s, $f, $l) { $GLOBALS['y'] = "zz"; echo "g\n"; }
set_error_handler('g');
var_dump(str_pad($y, 4, $y));
echo "never\n";
