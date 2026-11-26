<?php
namespace A;
function f($x = '') { return __FUNCTION__ . $x; }
class C { static function s() { return __METHOD__; } function m() { return __METHOD__; } }
const K = 'A\K';
function y($b) { return $b ? 'y' : 'n'; }
echo "3: ", y(function_exists('A\f')), y(function_exists('\A\f')), y(function_exists('a\F')), y(function_exists('f')), y(function_exists('\strlen')), y(function_exists('A\strlen')), "\n";
echo "6: ", y(defined('A\K')), y(defined('\A\K')), y(defined('a\K')), y(defined('A\k')), y(defined('K')), "\n";
echo "7: ", constant('A\K'), " ", constant('\A\K'), " ", constant('\PHP_INT_SIZE'), "\n";
echo "15: ", y(method_exists('\A\C', 's')), y(method_exists('a\c', 'S')), y(property_exists('\A\C', 'x')), "\n";
echo "16: ", get_class(new ('\A\C')), " ", get_class(new ('a\c')), "\n";
echo "17: ", y(class_exists('\\\\A\\C')), y(function_exists('\\\\A\\f')), " (two leading backslashes)\n";
echo "18: ", y(function_exists('A\\\\f')), y(function_exists('A\f\\')), y(function_exists('')), "\n";
