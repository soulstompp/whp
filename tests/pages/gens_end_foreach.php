<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function g($n) { try { yield 1; yield 2; } finally { echo "[", $n, "] "; } }
function gl($n) { $o = new D($n . ".o"); try { yield spl_object_id($o); } finally { echo "[", $n, "] "; } }
function o1() { $o = new D("o1.o"); foreach (g("w1") as $v) { yield $v; } }
function o2() { $o = new D("o2.o"); try { foreach (g("w2") as $v) { yield $v; } } finally { echo "[o2] "; } }
$x = o1(); $x->current();
$y = o2(); $y->current();
echo "end\n";
