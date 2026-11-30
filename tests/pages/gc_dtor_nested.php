<?php
// A collection with destructors to run: what they hold is freed when they are, and a second pass
// frees what is garbage after them.
class A { public $x; public $y; function __destruct() { echo static::class, " gone\n"; } }
class B extends A {}
class E extends A {}
function show($n) { $r = gc_collect_cycles(); $s = gc_status(); echo "$n: $r runs ", $s['runs'], " collected ", $s['collected'], "\n"; }
$a = new stdClass; $a->self = $a; $a->d = new A; unset($a); show('A under a cycle');
$a = new stdClass; $a->self = $a; $a->d = new A; $a->d->x = [new stdClass]; unset($a); show('A holding an array, under a cycle');
$d = new A; $d->x = $d; unset($d); show('A itself');
$d = new A; $d->x = [new stdClass, $d]; unset($d); show('A itself through an array');
$a = new stdClass; $d = new A; $a->d = $d; $d->x = $a; unset($a, $d); show('A and an object');
$a = new A; $b = new B; $a->x = $b; $b->x = $a; unset($a, $b); show('A and B');
$a = new A; $a->x = $a; $a->y = new B; unset($a); show('A itself, holding B');
$o = new stdClass; $o->o = $o; $o->d = new A; $o->d->x = new E; unset($o); show('A holding E, under a cycle');
$a = new A; $a->x = $a; $a->y = new stdClass; $a->y->z = $a; unset($a); show('A in two cycles');
