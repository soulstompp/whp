<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
$runs = 0;
include 'inc/inc_gorder_twice.php';
$GLOBALS['z'] = new D('z');
include 'inc/inc_gorder_twice.php';
$a = new D('a');
echo "end\n";
