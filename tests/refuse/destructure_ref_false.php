<?php
echo "a\n";
$f = false;
[&$a] = $f;
var_dump($a, $f);
echo "b\n";
