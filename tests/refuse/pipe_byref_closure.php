<?php $v = 1; echo "a\n"; var_dump($v |> function (&$x) { $x = 9; return $x; }); echo $v, "\n"; // refused here
