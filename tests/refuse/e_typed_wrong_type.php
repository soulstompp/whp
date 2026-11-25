<?php
class A { public int $x = 0; }
$a = new A;
$a->x = "not a number"; // refused here
