<?php
echo "a\n";
$s = "abc";
[$s[0]] = ["xy"];
var_dump($s);
echo "b\n";
