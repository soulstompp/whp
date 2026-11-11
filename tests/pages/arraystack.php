<?php
function show($a) { foreach ($a as $k => $v) { echo $k, "=", var_export($v, true), " "; } echo "\n"; }
$a = [1]; echo array_push($a, 2, 3), " "; show($a);
$a = ['k' => 1, 5 => 2]; array_push($a, 9); show($a);
$a = [1, 2, 3]; var_dump(array_pop($a)); show($a);
$a = []; var_dump(array_pop($a));
$a = [5 => 'a', 'k' => 'b', 9 => 'c']; var_dump(array_shift($a)); show($a);
$a = [1, 2]; echo array_unshift($a, 0, -1), " "; show($a);
$a = ['k' => 1, 3 => 2]; array_unshift($a, 'z'); show($a);
$a = [1, 2, 3]; array_pop($a); $a[] = 'n'; show($a);
