<?php
class D { public $n; function __construct($n) { $this->n = $n; } function __destruct() { echo "~", $this->n, " "; } }
function g1() { $a = new D('a'); $b = new D('b'); yield new D('cur') => new D('val'); }
echo "1: "; $g = g1(); $g->current(); unset($g); echo "\n";
function g2() { $a = new D('a'); foreach ([new D('w')] as $x) { yield new D('v'); } }
echo "2: "; $g = g2(); $g->current(); unset($g); echo "\n";
function inner() { $i = new D('i'); yield 1; }
function g3() { $a = new D('a'); yield from inner(); }
echo "3: "; $g = g3(); $g->current(); unset($g); echo "\n";
function g4() { $a = new D('a'); try { yield 1; } finally { echo "[fin] "; } }
echo "4: "; $g = g4(); $g->current(); unset($g); echo "\n";
function g5() { $a = new D('a'); try { yield new D('v'); } finally { echo "[fin] "; } }
echo "5: "; $g = g5(); $g->current(); unset($g); echo "\n";
function g6() { $a = new D('a'); try { echo "[t] "; } finally { echo "[f1] "; yield 1; echo "[f2] "; } }
echo "6: "; $g = g6(); $g->current(); unset($g); echo "\n";
function g7($p) { $a = new D('a'); yield 1; }
echo "7: "; $g = g7(new D('p')); $g->current(); unset($g); echo "\n";
function g8() { $a = new D('a'); return new D('r'); yield; }
echo "8: "; $g = g8(); $g->current(); echo "|"; unset($g); echo "\n";
echo "end\n";
