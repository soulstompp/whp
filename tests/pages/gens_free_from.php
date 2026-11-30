<?php
class D { public $n; function __construct($n) { $this->n = $n; } function __destruct() { echo "~", $this->n, " "; } }
function g1() { $a = new D('a'); yield from [new D('e0'), new D('e1')]; }
echo "1: "; $g = g1(); $g->current(); unset($g); echo "\n";
$d = new D('cap');
$mk = function () use ($d) { $a = new D('a'); yield 1; };
unset($d);
echo "3: "; $g = $mk(); $g->current(); unset($mk); echo "| "; unset($g); echo "\n";
class K { public $n; function __construct($n) { $this->n = $n; } function __destruct() { echo "~", $this->n, " "; } function gen() { $a = new D('a'); yield 1; } }
echo "4: "; $g = (new K('this'))->gen(); $g->current(); unset($g); echo "\n";
function inner() { $i = new D('i'); yield 1; }
function g5() { $a = new D('a'); $r = yield from inner(); }
echo "5: "; $g = g5(); $g->current(); unset($g); echo "\n";
function g6() { $a = new D('a'); foreach ([new D('w')] as $x) { yield from inner(); } }
echo "6: "; $g = g6(); $g->current(); unset($g); echo "\n";
function g7() { $a = new D('a'); yield new D('v') => new D('k'); }
echo "7: "; $g = g7(); $g->current(); $g->next(); echo "| "; unset($g); echo "\n";
function g8() { $a = new D('a'); $b = yield new D('v'); echo "[b] "; yield 2; }
echo "8: "; $g = g8(); $g->current(); $g->send(new D('sent')); echo "| "; unset($g); echo "\n";
echo "end\n";
