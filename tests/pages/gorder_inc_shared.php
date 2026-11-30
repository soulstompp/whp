<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
$b = new D('b');
include 'inc/inc_gorder_shared.php';
$a2 = new D('a2');
echo "end\n";
if (false) { $a = 0; }
