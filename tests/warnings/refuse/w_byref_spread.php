<?php
function inc(&$x) { $x++; return $x; }
$w = 1;
var_dump(call_user_func_array('inc', [$w])); // refused here
