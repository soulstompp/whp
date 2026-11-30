<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function g($n) { try { yield 1; yield 2; } finally { echo "[", $n, "] "; } }
function gl($n) { $o = new D($n . ".o"); try { yield spl_object_id($o); } finally { echo "[", $n, "] "; } }
$gg = g("global"); $gg->current();
$go = new D("global-o");
function f() { $l = g("local"); $l->current(); $o = new D("o"); echo "exit "; exit(0); }
function o3() { $o = new D("o3.o"); try { yield 1; } finally { echo "[o3] "; } }
$x = o3(); $x->current();
f();
