<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function g($n) { try { yield 1; yield 2; } finally { echo "[", $n, "] "; } }
function gl($n) { $o = new D($n . ".o"); try { yield spl_object_id($o); } finally { echo "[", $n, "] "; } }
function b() { $o = new D("b.o"); try { yield spl_object_id($o); } finally { echo "[b] "; } }
function a() { $b = b(); $j = $b->current(); try { yield spl_object_id($b) . " b.o " . $j; } finally { echo "[a] "; } }
$arr = [a()];
$m = [new D("m")];
$j = $arr[0]->current();
echo "ids a ", spl_object_id($arr[0]), " m ", spl_object_id($m[0]), " b ", $j, "\n";
echo "end\n";
