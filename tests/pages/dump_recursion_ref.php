<?php
// var_dump writes an object it meets again as `*RECURSION*`, a reference's `&` never before it.
$o = new stdClass; $o->self = $o; var_dump($o);
$p = new stdClass; $p->r = &$p; var_dump($p);
$q = new stdClass; $q->a = [$q]; var_dump($q);
$s = new stdClass; $t = new stdClass; $s->t = &$t; $t->s = $s; var_dump($s);
$u = new stdClass; $u->v = new stdClass; $u->v->back = &$u->v; var_dump($u);
$a = new stdClass;
$a->x0 = new stdClass;
$a->x0->y0 = 'a';
$a->x0->y1 =& $a->x0;
$a->x0->y2 =& $a->x0;
$a->x0->y0 = 'b';
var_dump($a);
$b = new stdClass();
$b->a = array();
$b->a[0] =& $b;
var_dump($b);
$c = array();
$c[0] = new stdClass();
$c[0]->a = array();
$c[0]->a[0] =& $c[0];
var_dump($c[0]);
var_dump($c);
$r = [new stdClass];
$r[1] = &$r[0];
var_dump($r);
