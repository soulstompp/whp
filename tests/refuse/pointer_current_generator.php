<?php function g() { yield 1; } $g = g(); echo "a\n"; var_dump(current($g)); echo "b\n"; // refused here
