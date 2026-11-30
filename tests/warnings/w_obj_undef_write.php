<?php
// A compound assignment or a step through a property not set: PHP's warning, then the write.
class A { public $d; }
$o = new stdClass;
$o->c .= "x";
var_dump($o->c);
$o->n++;
var_dump($o->n);
$o->p += 2;
var_dump($o->p);
$o->arr[] = 1;
$o->arr2['k'] = 2;
var_dump($o->arr, $o->arr2);
++$o->q;
var_dump($o->q);
$o->r ??= 5;
var_dump($o->r);
$o->x['k'] .= 's';
var_dump($o->x);
$o->y['k']++;
var_dump($o->y);
$o->z[] .= 'q';
var_dump($o->z);
$a = new A;
$a->e['k'] .= 's';
unset($a->d);
$a->d .= 't';
$a->f[] .= 'q';
$a->g++;
var_dump($a);
echo "end\n";
