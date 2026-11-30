<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function g($n) { try { yield 1; yield 2; } finally { echo "[", $n, "] "; } }
function gl($n) { $o = new D($n . ".o"); try { yield spl_object_id($o); } finally { echo "[", $n, "] "; } }
function c3() { try { yield 1; } finally { echo "[c] "; } }
function b3() { $c = c3(); $c->current(); try { yield 1; } finally { echo "[b] "; } }
function a3() { $b = b3(); $b->current(); $o = new D("a.o"); try { yield 1; } finally { echo "[a] "; } }
$x = a3(); $x->current();
$y = new D("y");
echo "end\n";
