<?php
echo "a\n";
$f = false;
$f[0] = 1; // refused here
var_dump($f);
echo "b\n";
