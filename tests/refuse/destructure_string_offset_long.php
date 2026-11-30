<?php
echo "a\n";
$s = "abc";
[$s[0]] = ["xy"]; // refused here
var_dump($s);
echo "b\n";
