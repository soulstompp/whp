<?php
function show($a) { foreach ($a as $k => $v) { echo $k, "=", var_export($v, true), " "; } echo "\n"; }
$a = [10 => 'a', 2 => 'b', 'k' => 'c', '1' => 'd']; ksort($a); show($a); // refused here
