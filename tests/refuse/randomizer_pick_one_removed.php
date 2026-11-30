<?php
$r = new Random\Randomizer(new Random\Engine\Mt19937(8));
$a = [1, 2, 3, 4, 5];
unset($a[1]);
echo implode(',', $r->pickArrayKeys($a, 2)), "\n";
echo implode(',', $r->pickArrayKeys($a, 1)), "\n"; // refused here
