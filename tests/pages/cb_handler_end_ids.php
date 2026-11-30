<?php
class D { public $self; function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
class E { function __construct(public $n) {} function __destruct() { echo "E", $this->n, "\n"; throw new Exception("dtor " . $this->n); } }
set_exception_handler(function ($e) { echo "h:", $e->getMessage(), "\n"; });
$a = [new E(1), new D("in array")];
$e = new E(2);
$d = new D("d");
$cycle = new D("cyc"); $cycle->self = $cycle;
echo "end\n";
