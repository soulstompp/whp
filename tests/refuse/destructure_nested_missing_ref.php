<?php
echo "a\n";
$arr = [1];
[$x, [&$a]] = $arr;
var_dump($arr);
echo "b\n";
