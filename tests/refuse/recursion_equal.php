<?php
$a = [1];
$a[] = &$a;
$b = [1];
$b[] = &$b;
echo "a\n";
var_dump($a == $b); // refused here
echo "b\n";
