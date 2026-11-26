<?php
echo "a\n";
$n = "GLOBALS";
$$n = 1;
var_dump($n, gettype($GLOBALS));
echo "b\n";
