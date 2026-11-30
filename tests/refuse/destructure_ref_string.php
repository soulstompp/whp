<?php
echo "a\n";
$s = "ab";
[&$a] = $s;
var_dump($a);
echo "b\n";
