<?php
#[AllowDynamicProperties] class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; if ($this->n === 'p') { unset($GLOBALS['m1'], $GLOBALS['m2']); echo "unset m\n"; } } }
$p = new D('p'); $p2 = $p;
$m1 = new D('m'); $m2 = $m1;
$q = new D('q'); $q2 = $q;
echo "end\n";
