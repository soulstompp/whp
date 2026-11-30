<?php function &g() { $x = 1; yield $x + 1; } echo "a\n"; foreach (g() as &$v) { echo $v, "\n"; } unset($v); echo "b\n"; // refused here
