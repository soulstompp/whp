<?php
function show($a) { foreach ($a as $k => $v) { echo $k, "=", var_export($v, true), " "; } echo "\n"; }
$a = [true, false, 0, 1]; sort($a); show($a); // refused here
