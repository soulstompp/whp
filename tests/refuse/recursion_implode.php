<?php
$a = [1];
$a[] = &$a;
echo "a\n";
echo implode(",", $a); // refused here
echo "b\n";
