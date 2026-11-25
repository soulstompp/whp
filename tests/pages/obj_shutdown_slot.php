<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " id ", spl_object_id($this), "\n"; } }
$a = new D('a');
$b = new D('b');
$bb = $b;
unset($a);
$c = new D('c-made-last');
$cc = $c;
echo "end of script\n";
