<?php $a = [1, 2]; echo "a\n"; array_walk($a, function ($v, $k, $x) { echo $v; }); echo "b\n";
