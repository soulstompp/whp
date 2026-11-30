<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
function mk() { global $g; $g = new D('g'); }
$a = new D('a');
mk();
$b = new D('b');
echo "end\n";
