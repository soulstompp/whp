<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
register_shutdown_function(function () { echo "sd "; });
var_dump(set_exception_handler(function ($e) { echo "handler(", get_class($e), ":", $e->getMessage(), " line ", $e->getLine(), ") "; }));
$d = new D("d");
function f() { $l = new D("l"); throw new RuntimeException("x"); }
f();
echo "never\n";
