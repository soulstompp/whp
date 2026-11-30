<?php
require_once __DIR__ . "/../../../php/whp.php";
use function Whp\{map, filter, take, array_map, array_filter};
echo "before\n";
foreach ([1, 2] |> map(function ($x) { echo "x$x\n"; exit(0); }) as $v) {} // refused here
