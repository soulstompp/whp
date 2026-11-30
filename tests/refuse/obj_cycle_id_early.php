<?php
class N { public $v = 1; }
function f() { $a = [new N]; $a[] = &$a; } // refused here
f();
$o = new N;
var_dump($o);
