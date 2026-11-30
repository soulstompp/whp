<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function sd() { $x = new D("x"); echo "sd "; }
register_shutdown_function('sd');
$d = new D("d");
exit(2);
