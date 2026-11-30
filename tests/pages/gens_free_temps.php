<?php
class D { public $n; function __construct($n) { $this->n = $n; } function __destruct() { echo "~", $this->n, " "; } }
class K { public $n; function __construct($n) { $this->n = $n; } function __destruct() { echo "~", $this->n, " "; } function gen() { $a = new D('a'); foreach ([new D('w')] as $x) { yield new D('v'); } } }
echo "1: "; $g = (new K('this'))->gen(); $g->current(); unset($g); echo "\n";
echo "2: "; $d = new D('cap'); $m = function () use ($d) { $a = new D('a'); foreach ([new D('w')] as $x) { yield 1; } }; unset($d); $g = $m(); $g->current(); unset($m); unset($g); echo "\n";
function g5() { $a = new D('a'); foreach ([new D('w')] as $x) { echo new D('cat') . (yield 1); } }
echo "5: "; $g = g5(); $g->current(); unset($g); echo "\n";
echo "end\n";
