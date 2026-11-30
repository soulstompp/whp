<?php
// Reading a property of a value that is no object: null, with PHP's warning.
$n = null; var_dump($n->a);
$t = true; var_dump($t->a);
$f = false; var_dump($f->a);
$i = 5; var_dump($i->a);
$x = 1.5; var_dump($x->a);
$s = "str"; var_dump($s->a);
$a = [1]; var_dump($a->a);
var_dump($n->a->b);
$name = "dyn"; var_dump($n->$name);
var_dump($n->{"x y"});
var_dump($n->{5});
var_dump($n->{null});
var_dump($n->{true});
var_dump($n->{1.5});
var_dump($n->{"\0x"});
var_dump($n?->a);
echo $n->a, "|\n";
var_dump(isset($n->a), empty($n->a), $n->a ?? 'd');
function f() { return null; }
var_dump(f()->a);
echo "x{$n->a}y\n";
echo "x$n->a y\n";
var_dump($n->a + 1);
var_dump(@$n->a);
var_dump($undefined->a);
var_dump(error_get_last()['message']);
echo "end\n";
