<?php
require_once __DIR__ . "/../../../php/whp.php";
use function Whp\{map, filter, take, array_map, array_filter};
echo "before\n";
$g = [1, 2] |> map("abs");
echo $g->current(), "\n";
$g->throw(new LogicException("in")); // refused here
