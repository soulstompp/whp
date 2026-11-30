<?php
mt_srand(4);
$a = ['x' => 1, 'y' => 2, 'z' => 3];
unset($a['z']);
echo array_rand($a), "\n";
$a['w'] = 4;
echo array_rand($a), "\n"; // refused here
