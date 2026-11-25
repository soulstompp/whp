<?php
#[AllowDynamicProperties] class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
$a = new D('a'); $b = new D('b'); $c = new D('c');
$a->next = $b; $b->next = $c; $c->next = $a;
$x = new D('x'); $x->me = $x;
unset($x, $b, $c, $a);
echo "collect=", gc_collect_cycles(), "\n";
$p = new D('p'); $q = new D('q'); $p->q = $q; $q->p = $p; unset($q, $p);
echo "collect=", gc_collect_cycles(), "\n";
$p = new D('p2'); $q = new D('q2'); $p->q = $q; $q->p = $p; unset($p, $q);
echo "collect=", gc_collect_cycles(), "\n";
