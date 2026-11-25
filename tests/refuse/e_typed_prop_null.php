<?php
class A { public int $i = 0; }
$a = new A;
$a->i = null; // refused here
