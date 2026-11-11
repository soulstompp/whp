<?php
$a = [[1, 2]];
echo "a\n";
foreach ($a as [&$p, $q]) { $p = 9; }
echo $a[0][0], "\n";
