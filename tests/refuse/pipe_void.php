<?php function nothing($x): void { echo "[$x]"; } echo "a\n"; var_dump(1 |> nothing(...)); echo "b\n";
