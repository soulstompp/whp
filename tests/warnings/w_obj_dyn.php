<?php
// Making a property on an object whose class declares none of that name: PHP's deprecation.
class A { public $d = 1; }
function f() { echo "[f]"; return 1; }
$a = new A;
$a->x = 1;
$a->x = 2;
$a->y .= "s";
$a->z++;
$a->w[] = 1;
$a->v['k'] = 1;
$r = &$a->u;
$a->t ??= 3;
$a->{"s p"} = 4;
$a->{"c\0d"} = 5;
$a->o = f();
echo "\n";
list($a->l1, $a->l2) = [1, 2];
foreach ([1] as $a->fe) {}
var_dump($a);
$b = new A;
$b->x = 9;
unset($a->d);
$a->d = 5;
#[AllowDynamicProperties]
class B {}
$bb = new B; $bb->q = 1;
class C extends B {}
$cc = new C; $cc->q = 1;
$s = new stdClass; $s->q = 1;
class D extends stdClass {} $dd = new D; $dd->q = 1;
$e = new Exception("m"); $e->extra = 1;
$q = @($b->silenced = 1);
var_dump(error_get_last()['message']);
function g($o) { $o->inside = 2; }
@g($b);
var_dump(error_get_last()['line']);
$c = clone $b;
$c->more = 1;
echo "end\n";
