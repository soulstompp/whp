<?php
echo "a\n";
$s = "ab";
[$s[4]] = ["x"];
var_dump($s);
echo "b\n";
