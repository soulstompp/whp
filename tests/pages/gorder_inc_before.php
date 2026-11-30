<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
include 'inc/inc_gorder_two.php';
$a = new D('a');
$b = new D('b');
echo "end\n";
