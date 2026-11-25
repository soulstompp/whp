<?php
class PB { public int $i = 0; }
$z = new PB;
$z->i = "1.5"; // refused here
var_dump($z->i);
$z->i = 7.5;
var_dump($z->i);
