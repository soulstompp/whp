<?php
echo "a\n";
$arr = [];
[null => &$a] = $arr; // refused here
var_dump($arr);
echo "b\n";
