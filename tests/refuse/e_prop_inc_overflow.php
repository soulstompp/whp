<?php
class A { public int $i = PHP_INT_MAX; }
$a = new A;
$a->i++; // refused here
