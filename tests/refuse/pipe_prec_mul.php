<?php function inc($x) { return $x + 1; } echo "a\n"; var_dump(1 |> inc(...) * 3); echo "b\n"; // refused here
