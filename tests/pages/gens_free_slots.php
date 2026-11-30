<?php
class D { public $n; function __construct($n) { $this->n = $n; } function __destruct() { echo "~", $this->n, " "; } }
class K { public $n; function __construct($n) { $this->n = $n; } function __destruct() { echo "~", $this->n, " "; } function gen() { $a = new D('a'); yield new D('k') => new D('v'); } }
echo "1: "; $g = (new K('this'))->gen(); $g->current(); unset($g); echo "\n";
$mk = function () { $a = new D('a'); yield new D('k') => new D('v'); };
$mk2 = function () use ($mk) { return $mk; };
echo "2: "; $d = new D('cap'); $m = function () use ($d) { $a = new D('a'); yield new D('k') => new D('v'); }; unset($d); $g = $m(); $g->current(); unset($m); echo "| "; unset($g); echo "\n";
echo "3: "; $d = new D('cap'); $m = function () use ($d) { $a = new D('a'); yield 1; return new D('r'); }; unset($d); $g = $m(); foreach ($g as $v) {} echo "| "; unset($m); echo "| "; unset($g); echo "\n";
echo "4: "; $d = new D('cap'); $m = function () use ($d) { $a = new D('a'); yield new D('k') => new D('v'); return new D('r'); }; unset($d); $g = $m(); $g->current(); $g->next(); echo "| "; unset($m); echo "| "; unset($g); echo "\n";
class K2 { public $n; function __construct($n) { $this->n = $n; } function __destruct() { echo "~", $this->n, " "; } function gen() { $a = new D('a'); yield 1; return new D('r'); } }
echo "5: "; $g = (new K2('this'))->gen(); $g->current(); $g->next(); echo "| "; unset($g); echo "\n";
function g6() { $a = new D('a'); yield new D('k') => new D('v'); return new D('r'); }
echo "6: "; $g = g6(); $g->current(); $g->next(); echo "| "; unset($g); echo "\n";
echo "end\n";
