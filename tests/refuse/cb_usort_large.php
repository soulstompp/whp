<?php
$a = range(1, 300);
shuffle($a);
echo "a\n";
usort($a, fn($x, $y) => $x <=> $y); // refused here
echo $a[0], "\n";
