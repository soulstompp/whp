<?php function g() { yield 1; return 2; } $g = g(); echo "a\n"; echo $g->getReturn(), "\n"; echo "b\n";
