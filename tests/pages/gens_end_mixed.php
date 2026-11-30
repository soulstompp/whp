<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function g($n) { try { yield 1; yield 2; } finally { echo "[", $n, "] "; } }
function gl($n) { $o = new D($n . ".o"); try { yield spl_object_id($o); } finally { echo "[", $n, "] "; } }
if (false) { $c = 0; $b = 0; }
$a = g("a"); $a->current();
$b = new D("b");
$c = g("c"); $c->current();
$d = new D("d");
echo "end\n";
