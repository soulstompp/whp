<?php
echo "a\n";
$rows = [5];
foreach ($rows as [&$a]) var_dump($a); // refused here
var_dump($rows);
echo "b\n";
