<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
if (false) { $c = 0; $b = 0; }
$a = new D('a');
$b = new D('b');
$c = new D('c');
echo "end\n";
