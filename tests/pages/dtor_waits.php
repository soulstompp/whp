<?php
class W { function __construct(public $n) {} function __destruct() { usleep(20000); echo "~", $this->n, "\n"; } }
$a = new W('mid');
unset($a);
echo "after mid\n";
function f() { $l = new W('local'); echo "in f\n"; }
f();
echo "after f\n";
$b = new W('end');
echo "end\n";
