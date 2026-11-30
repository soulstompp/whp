<?php
function g1() { yield 1; }
class K { function m() { yield 1; } static function s() { yield 2; } }
$c = function () { yield 3; };
var_dump(g1(), (new K)->m(), K::s());
print_r($c()); echo "\n";
print_r(g1()); echo "\n";
var_export(g1()); echo "\n";
echo json_encode(g1()), "\n";
var_dump((array) g1());
var_dump(get_object_vars(g1()));
var_dump(g1() == g1(), g1() == (new K)->m(), g1() < g1(), g1() <=> g1());
$g = g1();
var_dump($g == $g, $g === $g, g1() === g1());
var_dump(get_class($g), $g instanceof Iterator, $g instanceof Traversable, $g instanceof Generator, is_iterable($g), is_object($g), gettype($g), is_callable($g));
var_dump(method_exists($g, 'current'), method_exists($g, 'send'), method_exists('Generator', 'getReturn'), method_exists($g, '__construct'), is_callable([$g, 'current']));
print_r(get_class_methods($g));
print_r(class_implements($g));
var_dump(iterator_to_array(g1()));
var_dump(isset($g->x));
