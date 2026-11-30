<?php function addone(&$x) { $x++; return $x; } $v = 1; echo "a\n"; var_dump($v |> addone(...)); echo $v, "\n"; // refused here
