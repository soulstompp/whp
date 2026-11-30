<?php
require_once __DIR__ . "/../../../php/whp.php";
use function Whp\{map, filter, take, array_map, array_filter};
echo "before\n";
$c = map("abs");
$d = Closure::bind($c, null, null); // refused here
