<?php
require_once __DIR__ . "/../../../php/whp.php";
use function Whp\{map, filter, take, array_map, array_filter};
echo "before\n";
$e = new RuntimeException("made before");
try { foreach ([1] |> map(function ($x) use ($e) { throw $e; }) as $v) {} } catch (RuntimeException $c) { echo $c->getMessage(), "\n"; } // refused here
