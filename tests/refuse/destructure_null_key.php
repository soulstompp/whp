<?php
echo "a\n";
[null => $a] = ["" => 1]; // refused here
var_dump($a);
echo "b\n";
