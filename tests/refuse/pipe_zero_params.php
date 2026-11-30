<?php function none() { return func_get_args(); } echo "a\n"; var_dump(1 |> none(...)); echo "b\n";
