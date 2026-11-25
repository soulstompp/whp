<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
$a = new D('a');
$b = new D('b');
include 'inc/inc_gorder_two.php';
echo "end\n";
