<?php
// The value of a compound assignment to an element, a variable, PHP reads once it has reached
// the element; to a property, before.
$a .= $u;
$b = [];
$b['k'] .= $u;
$o = new stdClass;
$o->p .= $u;
$c = [];
$c['z'] += $u;
function f() { $b = []; $b[$k] .= $u; var_dump($b); }
f();
$d = ['x' => 'a'];
$v = 'b';
$d['x'] .= $v;
var_dump($a, $b, $o, $c, $d);
