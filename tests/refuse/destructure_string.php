<?php
echo "a\n";
$a = 1;
[$a, $b] = "ab"; // refused here
var_dump($a, $b);
echo "b\n";
