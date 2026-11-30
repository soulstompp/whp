<?php function inc(&$x) { $x++; return $x; } $v = 1; echo "a\n"; var_dump(call_user_func('inc', $v)); echo $v, "\n"; // refused here
