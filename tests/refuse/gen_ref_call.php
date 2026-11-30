<?php function val() { return 3; } function &g() { yield val(); } echo "a\n"; foreach (g() as &$v) { echo $v, "\n"; } unset($v); echo "b\n"; // refused here
