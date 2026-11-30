<?php $f = function (&$x) { $x++; return $x; }; $v = 1; echo "a\n"; var_dump($v |> $f); echo $v, "\n"; // refused here
