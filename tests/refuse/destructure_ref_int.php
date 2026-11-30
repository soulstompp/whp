<?php
echo "a\n";
$i = 5;
[&$a] = $i;
var_dump($a, $i);
echo "b\n";
