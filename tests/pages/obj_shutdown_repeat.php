<?php
#[AllowDynamicProperties] class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
$z = new D('Z');
$zz = [$z];
$y = new D('Y');
$x = new D('X');
$y->ref = $x;
echo "end of script\n";
