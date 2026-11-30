<?php $a = [1, 2]; echo "a\n"; var_dump(array_map(function (&$x) { $x *= 10; return $x; }, $a)); echo json_encode($a), "\n"; // refused here
