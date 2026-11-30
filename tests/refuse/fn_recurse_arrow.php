<?php echo "a\n"; $f = fn($n) => $n == 0 ? 0 : $f($n - 1); echo "b\n"; echo $f(2), "\n";
