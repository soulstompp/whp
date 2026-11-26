<?php declare(strict_types=1);
echo "a\n";
$one = [1];
var_dump(in_array(1, $one, 1)); // refused here
echo "b\n";
