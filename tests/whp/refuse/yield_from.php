<?php
require_once __DIR__ . "/../../../php/whp.php";
use function Whp\{map, filter, take, array_map, array_filter};
echo "before\n";
function outer() { yield from [1, 2] |> map("abs"); } // refused here
foreach (outer() as $v) { echo $v, "\n"; }
