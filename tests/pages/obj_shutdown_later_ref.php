<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
$a = new D('a');
$b = new D('b');
$c = new D('c');
$keep = $a;
$a2 = $b;
echo "end of script\n";
