<?php
require_once __DIR__ . "/../../../php/whp.php";
use function Whp\{map, filter, take, array_map, array_filter};
echo "before\n";
foreach ([1, 2] |> map(function ($x) { if ($x == 2) { throw new RuntimeException("two"); } return $x; }) as $v) { echo $v, "\n"; } // refused here
