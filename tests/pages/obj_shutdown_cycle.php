<?php
#[AllowDynamicProperties] class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
$c1 = new D('cycle-global'); $c1->me = $c1;
$x = new D('cycle-orphan'); $x->me = $x; unset($x);
$plain = new D('plain');
$p = new D('parent'); $p->child = new D('child'); $p->child->parent = $p;
echo "end of script\n";
