<?php
function f(&$x) {}
$s = "ab";
echo "a\n";
f($s[0]); // refused here
echo "b\n";
