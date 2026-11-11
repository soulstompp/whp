<?php
echo "a\n";
$s = "ab";
[&$a] = $s; // refused here
var_dump($a);
echo "b\n";
