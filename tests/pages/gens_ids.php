<?php
class D { public $n; function __construct($n) { $this->n = $n; } function __destruct() { echo "~", $this->n, " "; } }
function g() { yield 1; yield 2; }
foreach (g() as $v) { echo spl_object_id(new D('a')), "\n"; break; }
echo spl_object_id(new D('x')), "\n";
