<?php
echo "a\n";
[[$a, $b]] = [[1]]; // refused here
var_dump($b);
echo "b\n";
