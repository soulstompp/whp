<?php
function show($a) { foreach ($a as $k => $v) { echo $k, "=", var_export($v, true), " "; } echo "\n"; }
$a = [3, 1, 2]; var_dump(sort($a)); show($a);
$a = ['b' => 2, 'a' => 1, 'c' => 3]; sort($a); show($a);
$a = [3, 1, 2]; rsort($a); show($a);
$a = ['b' => 2, 'a' => 1, 'c' => 3]; asort($a); show($a);
$a = ['b' => 2, 'a' => 1, 'c' => 3]; arsort($a); show($a);
$a = ['b' => 2, 'a' => 1, 'c' => 3]; ksort($a); show($a);
$a = ['b' => 2, 'a' => 1, 'c' => 3]; krsort($a); show($a);
$a = [1.5, 1, 2, -0.5]; sort($a); show($a);
$a = ["banana", "apple", "Cherry"]; sort($a); show($a);
$a = ["10", "9", "2", "1"]; sort($a); show($a);
$a = [3, "3", 2]; sort($a); show($a);
$a = ['x' => 1, 'y' => 1, 'z' => 0]; asort($a); show($a);
$a = []; sort($a); show($a);
$a = [3, 1, 2]; sort($a, SORT_STRING); show($a);
$a = ["10", "9"]; sort($a, SORT_STRING); show($a);
