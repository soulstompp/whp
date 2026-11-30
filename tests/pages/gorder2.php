<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
$c = null;
$a = new D('a');
$b = new D('b');
$c = new D('c');
echo "end\n";
