<?php
class A { public $declared = 1; }
$a = new A;
$a->dynamic = 2; // refused here
echo $a->dynamic, "\n";
$a->dynamic = 3;
echo $a->dynamic, "\n";
$b = new A;
$b->dynamic = 4;
