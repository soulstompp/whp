<?php
echo "a\n";
$s = "ab";
$arr = [1];
[&$s[0]] = $arr; // refused here
echo "b\n";
