<?php
echo "a\n";
$arr = [5];
[[&$a]] = $arr;
var_dump($arr);
echo "b\n";
