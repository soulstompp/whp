<?php
echo "a\n";
$arr = [];
[null => &$a] = $arr;
var_dump($arr);
echo "b\n";
