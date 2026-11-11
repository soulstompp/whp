<?php
echo "a\n";
$i = 5;
[&$a] = $i; // refused here
var_dump($a, $i);
echo "b\n";
