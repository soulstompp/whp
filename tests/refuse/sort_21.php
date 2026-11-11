<?php
function show($a) { foreach ($a as $k => $v) { echo $k, "=", var_export($v, true), " "; } echo "\n"; }
$a = [null, 0, "", "a"]; sort($a); show($a); // refused here
