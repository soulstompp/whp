<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function g($n) { try { yield 1; yield 2; } finally { echo "[", $n, "] "; } }
function gl($n) { $o = new D($n . ".o"); try { yield spl_object_id($o); } finally { echo "[", $n, "] "; } }
$a = g("a"); $a->current(); $a2 = $a;
$b = g("b"); $b->current();
$o = new D("o"); $o2 = $o;
$c = new D("c");
echo "end\n";
