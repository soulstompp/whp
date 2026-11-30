<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
function mk() { global $g; $g = new D('g'); }
mk();
$a = new D('a');
$b = new D('b');
echo "end\n";
