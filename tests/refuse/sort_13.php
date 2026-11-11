<?php
function show($a) { foreach ($a as $k => $v) { echo $k, "=", var_export($v, true), " "; } echo "\n"; }
$a = ["10", "9a", "2"]; sort($a); show($a); // refused here
