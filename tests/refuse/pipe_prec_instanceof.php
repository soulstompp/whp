<?php function inc($x) { return $x + 1; } echo "a\n"; var_dump(1 |> inc(...) instanceof Closure); echo "b\n";
