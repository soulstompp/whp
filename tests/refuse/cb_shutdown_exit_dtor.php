<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
$d = new D("d");
register_shutdown_function(function () { echo "one "; exit(3); });
register_shutdown_function(function () { echo "two "; });
echo "end\n";
