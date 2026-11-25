<?php
#[AllowDynamicProperties] class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
$a = [new D('in-array')]; $a[] = &$a; unset($a);
echo "unset\n";
echo "collect=", gc_collect_cycles(), "\n"; // refused here
echo "end\n";
