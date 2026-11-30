<?php
// Reading a property an object does not have: null, with PHP's warning.
namespace App;
class A { public $x = 1; public $y = 2; private $p = 3; function rp() { return $this->nope; } }
class B extends A { function priv() { return $this->p; } }
$a = new A;
var_dump($a->nope);
unset($a->x);
var_dump($a->x);
var_dump($a->rp());
var_dump((new B)->priv());
$o = new \stdClass;
var_dump($o->nope);
echo $o->nope, "|\n";
echo "i{$o->nope}j\n";
var_dump($o->nope + 1);
var_dump($o->{"a b"});
var_dump($o->{1});
var_dump($o->{"a\0b"});
var_dump($o->nope->deeper);
var_dump(isset($o->nope), $o->nope ?? 'dflt');
var_dump(@$o->nope);
$k = "kk"; var_dump($o->$k);
var_dump((new A)->zz);
$last = error_get_last();
var_dump($last['type'], $last['message'], $last['line']);
echo "end\n";
