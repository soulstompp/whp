<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
set_exception_handler(function ($e) { echo "h:", $e->getMessage(), "\n"; });
$d = new D("d");
register_shutdown_function(function () { echo "sd\n"; });
class E { function __destruct() { throw new Exception("dtor"); } }
$e = new E;
echo "end\n";
