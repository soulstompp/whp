<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function g($n) { try { yield 1; yield 2; } finally { echo "[", $n, "] "; } }
function gl($n) { $o = new D($n . ".o"); try { yield spl_object_id($o); } finally { echo "[", $n, "] "; } }
$mk = function ($n) { try { yield 1; } finally { echo "[", $n, "] "; } };
$o = new D("o");
$x = $mk("cl"); $x->current();
echo "ids mk ", spl_object_id($mk), " o ", spl_object_id($o), " x ", spl_object_id($x), "\n";
echo "end\n";
