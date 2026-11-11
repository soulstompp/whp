<?php
class A { public $x = 1; }
$a = new A;
var_dump($a->nope); // refused here
$s = new stdClass;
var_dump($s->nope);
echo "after\n";
