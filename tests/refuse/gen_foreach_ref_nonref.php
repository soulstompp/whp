<?php function g() { $x = 1; yield $x; } echo "a\n"; foreach (g() as &$v) { echo $v, "\n"; } echo "b\n";
