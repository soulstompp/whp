<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function g($n) { try { yield 1; yield 2; } finally { echo "[", $n, "] "; } }
function gl($n) { $o = new D($n . ".o"); try { yield spl_object_id($o); } finally { echo "[", $n, "] "; } }
function h($o) { try { yield 1; } finally { echo "[h] "; } }
$objs = [new D("o")];
$arr = [h($objs[0])];
$arr[0]->current();
$m = [new D("m")];
echo "ids o ", spl_object_id($objs[0]), " h ", spl_object_id($arr[0]), " m ", spl_object_id($m[0]), "\n";
echo "end\n";
