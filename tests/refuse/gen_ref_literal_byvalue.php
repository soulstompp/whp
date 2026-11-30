<?php function &g() { yield 1; } echo "a\n"; foreach (g() as $v) { echo $v, "\n"; } echo "b\n"; // refused here
