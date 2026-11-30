<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
function inner() { $l1 = new D('inner-local'); exit(0); }
function outer() { $l2 = new D('outer-local'); inner(); }
$g1 = new D('global-1');
$g2 = new D('global-2');
outer();
