<?php
echo "a\n";
$n = "GLOBALS";
$$n = 1;
var_dump($n, gettype($GLOBALS)); // refused here
echo "b\n";
