<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
$a = new D('a');
if (false) { include 'inc/inc_gorder_named_first.php'; }
if (true) { include 'inc/inc_gorder_two.php'; }
$b = new D('b');
echo "end\n";
