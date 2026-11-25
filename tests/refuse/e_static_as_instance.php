<?php
class S { public static $n = 1; }
$s = new S;
var_dump($s->n); // refused here
$s->n = 5;
echo S::$n, "\n";
