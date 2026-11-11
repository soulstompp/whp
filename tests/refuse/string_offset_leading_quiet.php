<?php
$s = "abc";
echo "a\n";
echo $s["1x"] ?? 'd', "\n"; // refused here
echo "b\n";
