<?php
require_once __DIR__ . "/../../../php/whp.php";
use function Whp\{map, filter, take, array_map, array_filter};
echo "before\n";
print_r([1, 2] |> take(1)); // refused here
