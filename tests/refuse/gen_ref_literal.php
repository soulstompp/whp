<?php function &g() { yield 1; yield 2; } echo "a\n"; foreach (g() as &$v) { echo $v, "\n"; } unset($v); echo "b\n"; // refused here
