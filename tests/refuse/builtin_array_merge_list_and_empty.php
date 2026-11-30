<?php
$t = [1, 2, 3]; unset($t[2]); next($t);
$r = array_merge($t, []); // refused here
var_dump(current($r)); $r[] = "x"; echo json_encode($r), "\n";
