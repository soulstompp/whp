<?php
$a = [1];
$a[] = &$a;
echo "a\n";
print_r($a); // refused here
echo "b\n";
