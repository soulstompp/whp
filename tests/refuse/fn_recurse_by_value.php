<?php echo "a\n"; $f = function ($n) use ($f) { return $n == 0 ? 0 : $f($n - 1); }; echo "b\n"; echo $f(2), "\n";
