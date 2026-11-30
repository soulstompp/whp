<?php
require_once __DIR__ . "/../../../php/whp.php";
use function Whp\{map, filter, take, array_map, array_filter};
echo "before\n";
var_dump(array_map(array: [1], callback: "abs")); // refused here
