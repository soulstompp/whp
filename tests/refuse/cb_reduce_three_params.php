<?php echo "a\n"; var_dump(array_reduce([1, 2], fn($c, $x, $k) => $c + 1, 0)); echo "b\n";
