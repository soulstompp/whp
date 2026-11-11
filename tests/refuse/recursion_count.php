<?php
$a = [1];
$a[] = &$a;
echo "a\n";
echo count($a), count($a, COUNT_RECURSIVE), "\n"; // refused here
echo "b\n";
