<?php
mt_srand(5);
$a = [1, 2, 3, 4, 5];
unset($a[1]);
echo array_rand($a), "\n";
$b = $a;
$b[] = 7;
echo array_rand($b), "\n"; // refused here
