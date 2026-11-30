<?php
$a = range(1, 2 ** 20);
echo count(array_merge_recursive(...array_fill(0, 2 ** 9, $a))), "\n"; // refused here
