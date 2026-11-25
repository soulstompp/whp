<?php
class A { public int $i = 0; }
$a = new A;
$r = &$a->i;
$r = "abc"; // refused here
