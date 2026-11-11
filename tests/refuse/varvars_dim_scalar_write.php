<?php
echo "a\n";
$n = "v";
$v = 5;
$$n[0] = 1; // refused here
var_dump($v);
echo "b\n";
