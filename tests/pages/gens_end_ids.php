<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function g($n) { try { yield 1; yield 2; } finally { echo "[", $n, "] "; } }
function gl($n) { $o = new D($n . ".o"); try { yield spl_object_id($o); } finally { echo "[", $n, "] "; } }
$t1 = new stdClass; $t2 = new stdClass; unset($t1); unset($t2);
$arr = [g("p"), g("q")]; $arr[0]->current(); $arr[1]->current();
echo "ids p ", spl_object_id($arr[0]), " q ", spl_object_id($arr[1]), "\n";
echo "end\n";
