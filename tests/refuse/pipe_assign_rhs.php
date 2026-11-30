<?php function inc($x) { return $x + 1; } echo "a\n"; $r = 1 |> $f = inc(...); var_dump($r); echo "b\n"; // refused here
