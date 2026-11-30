<?php
declare(strict_types=1);
// call_user_func() given a spread or a named argument is a call of call_user_func() itself,
// which calls its callable as PHP's own code calls it: the arguments taken as code outside
// strict mode passes them, by value, a reference parameter warned of.
function f(int $a, int $b = 0) { return $a + $b; }
var_dump(call_user_func('f', ...['5']));
var_dump(call_user_func('f', b: '2', a: 1));
function h(...$xs) { return $xs; }
var_dump(call_user_func('h', 1, ...[2], x: 3));
function r(&$x) { $x++; }
$v = 1;
call_user_func('r', ...[$v]);
echo $v, "\n";
var_dump(call_user_func('strlen', ...['abc']));
var_dump(call_user_func('str_repeat', ...['ab', '2']));
var_dump(array_map('str_repeat', ['ab'], ['2']));
