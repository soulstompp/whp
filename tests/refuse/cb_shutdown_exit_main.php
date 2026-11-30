<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function f() { $l = new D("local"); register_shutdown_function(function () { echo "sd "; }); exit(4); }
$g = new D("g");
f();
