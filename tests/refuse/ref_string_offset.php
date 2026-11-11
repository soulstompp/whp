<?php
$s = "ab";
echo "a\n";
$r = &$s[0]; // refused here
echo "b\n";
