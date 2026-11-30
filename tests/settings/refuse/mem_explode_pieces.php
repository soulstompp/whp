<?php
// explode() of a million pieces under memory_limit=28M: PHP stops as the array's room grows, or
// runs on, as its allocator finds room beside what it holds; whp cannot tell which.
$s = str_repeat(',', 999999);
$r = explode(',', $s); // refused here
echo count($r), "\n";
