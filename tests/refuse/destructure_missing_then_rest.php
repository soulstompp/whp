<?php
echo "a\n";
[$a, $b, $c] = [1, 2 => 3]; // refused here
var_dump($a, $b, $c);
echo "b\n";
