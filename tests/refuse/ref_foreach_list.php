<?php
$a = [[1, 2]];
echo "a\n";
foreach ($a as [&$p, $q]) { $p = 9; } // refused here
echo $a[0][0], "\n";
