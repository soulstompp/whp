<?php
echo "a\n";
$s = "abc";
[$s[]] = ["x"]; // refused here
var_dump($s);
echo "b\n";
