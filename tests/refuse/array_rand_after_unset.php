<?php
mt_srand(3);
$a = ['x' => 1, 'y' => 2, 'z' => 3];
unset($a['y']);
echo implode(',', array_rand($a, 2)), "\n";
echo array_rand($a), "\n"; // refused here
