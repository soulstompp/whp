<?php
function r(&$x) { $x = 5; }
echo "a\n";
$a = [1, 2]; r(...$a); // refused here
var_dump($a);
