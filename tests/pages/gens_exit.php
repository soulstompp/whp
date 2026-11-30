<?php
class D { public $n; function __construct($n) { $this->n = $n; } function __destruct() { echo "~", $this->n, " "; } }
function g() { $d = new D('in'); try { yield 1; echo "[exit]"; exit; } finally { echo "[fin]"; } }
function h() { try { yield 1; } finally { echo "[h fin]"; } }
$hh = h(); $hh->current();
$keep = new D('keep');
foreach (g() as $v) { echo "v$v "; }
echo "never\n";
