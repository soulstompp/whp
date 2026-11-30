<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function g($n) { try { yield 1; yield 2; } finally { echo "[", $n, "] "; } }
function gl($n) { $o = new D($n . ".o"); try { yield spl_object_id($o); } finally { echo "[", $n, "] "; } }
function f() { static $s; $s = g("st"); $s->current(); }
class K { static $p; }
f();
K::$p = g("prop"); K::$p->current();
$a = g("a"); $a->current();
$o = new D("o");
echo "end\n";
