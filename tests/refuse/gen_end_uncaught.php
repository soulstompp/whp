<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function g($n) { try { yield 1; yield 2; } finally { echo "[", $n, "] "; } }
function gl($n) { $o = new D($n . ".o"); try { yield spl_object_id($o); } finally { echo "[", $n, "] "; } }
$gg = g("global"); $gg->current();
function f() { $l = g("local"); $l->current(); $o = new D("o"); throw new Exception("boom"); }
f();
