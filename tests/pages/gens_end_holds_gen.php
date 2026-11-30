<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function g($n) { try { yield 1; yield 2; } finally { echo "[", $n, "] "; } }
function gl($n) { $o = new D($n . ".o"); try { yield spl_object_id($o); } finally { echo "[", $n, "] "; } }
$arr = [gl("h")];
$m = [new D("m")];
$j = $arr[0]->current();
echo "ids h ", spl_object_id($arr[0]), " m ", spl_object_id($m[0]), " h.o ", $j, "\n";
echo "end\n";
