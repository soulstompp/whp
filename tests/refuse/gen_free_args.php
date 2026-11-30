<?php
// A generator stopped with a call's arguments under way, freed: PHP's command line lets go of
// its variables first, PHP's server through OPcache of the arguments first.
class D { public $n; function __construct($n) { $this->n = $n; } function __destruct() { echo "~", $this->n, " "; } }
function f() {}
function g1() { $a = new D('a'); $x = f(new D('arg'), yield 1); }
echo "1: "; $g = g1(); $g->current(); unset($g); echo "\n";
class K3 { public $n; function __construct($n) { $this->n = $n; } function __destruct() { echo "~", $this->n, " "; } function gen() { $a = new D('a'); f(new D('arg'), yield 1); } }
echo "2: "; $g = (new K3('this'))->gen(); $g->current(); unset($g); echo "\n";
function g3() { $a = new D('a'); foreach ([new D('w')] as $x) { f(new D('arg'), yield 1); } }
echo "3: "; $g = g3(); $g->current(); unset($g); echo "\n";
echo "end\n";
