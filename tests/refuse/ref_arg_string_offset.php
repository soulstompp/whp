<?php
function f(&$x) {}
$s = "ab";
echo "a\n";
f($s[0]);
echo "b\n";
