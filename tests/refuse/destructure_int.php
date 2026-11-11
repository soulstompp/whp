<?php
echo "a\n";
$a = 1;
[$a] = 5; // refused here
var_dump($a);
echo "b\n";
