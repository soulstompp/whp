<?php
$a = [1];
$a[] = &$a;
echo "a\n";
var_dump($a); // refused here
echo "b\n";
