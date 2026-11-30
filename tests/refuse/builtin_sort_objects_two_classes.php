<?php
class A { public $k = 1; } class B { public $k = 1; }
$a = [new A, new B, new A]; sort($a); // refused here
echo get_class($a[0]), "\n";
