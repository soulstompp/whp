<?php function opt($x, &$y = null) { return $x + 1; } $v = 1; echo "a\n"; var_dump($v |> opt(...)); echo "b\n";
