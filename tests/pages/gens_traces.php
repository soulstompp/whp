<?php
function g($a) { yield 1; throw new Exception("x"); }
function inner() { yield 1; throw new Exception("in"); }
function outer() { yield from inner(); }
function show($f) { try { $f(); } catch (Exception $e) { echo $e->getTraceAsString(), "\n--\n"; } }
show(function () { $g = g(5); $g->current(); $g->next(); });
show(function () { $g = g(5); foreach ($g as $v) {} });
show(function () { $g = outer(); foreach ($g as $v) {} });
show(function () { $g = outer(); $g->current(); $g->send(3); });
class D { public $n; function __construct($n) { $this->n = $n; } function __destruct() { echo "~", $this->n, " "; } }
foreach (g(1) as $v) { echo spl_object_id(new D('a')), "\n"; break; }
$g = g(1); $g->current(); echo spl_object_id($g), " ", spl_object_id(new D('b')), "\n";
