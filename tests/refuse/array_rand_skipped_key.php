<?php
mt_srand(7);
$a = [1, 2, 3];
$a[6] = 4;
echo array_rand($a), "\n";
unset($a[0]);
echo array_rand($a), "\n"; // refused here
