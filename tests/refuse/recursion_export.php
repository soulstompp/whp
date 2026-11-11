<?php
$a = [1];
$a[] = &$a;
echo "a\n";
var_export($a); // refused here
echo "b\n";
