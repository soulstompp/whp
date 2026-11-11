<?php
echo "a\n";
$arr = [5];
[[&$a]] = $arr; // refused here
var_dump($arr);
echo "b\n";
