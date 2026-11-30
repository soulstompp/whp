<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function g($n) { try { yield 1; yield 2; } finally { echo "[", $n, "] "; } }
function gl($n) { $o = new D($n . ".o"); try { yield spl_object_id($o); } finally { echo "[", $n, "] "; } }
#[AllowDynamicProperties] class P extends D {}
$arr = [new P("par")];
$m = [new D("m")];
$arr[0]->kid = new D("kid");
echo "ids par ", spl_object_id($arr[0]), " m ", spl_object_id($m[0]), " kid ", spl_object_id($arr[0]->kid), "\n";
echo "end\n";
