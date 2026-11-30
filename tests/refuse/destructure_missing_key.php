<?php
echo "a\n";
["x" => $a] = ["y" => 1]; // refused here
var_dump($a);
echo "b\n";
