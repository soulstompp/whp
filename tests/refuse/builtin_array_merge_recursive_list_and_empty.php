<?php
$t = [1, 2, 3]; unset($t[2]);
$r = array_merge_recursive([], $t); // refused here
$r[] = "x"; echo json_encode($r), "\n";
