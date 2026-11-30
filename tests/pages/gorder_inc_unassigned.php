<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
$a = new D('a');
include 'inc/inc_gorder_unassigned.php';
$GLOBALS['m'] = new D('m');
echo "end\n";
