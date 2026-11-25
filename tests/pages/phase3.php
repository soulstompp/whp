<?php
#[AllowDynamicProperties] class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " id ", spl_object_id($this), "\n"; } }
$p = new D('p');
$mid = new D('mid'); $mid2 = $mid;
$p->kid = new D('kid');
$alias = $p;
echo "end\n";
