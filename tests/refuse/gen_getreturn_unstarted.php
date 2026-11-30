<?php function g() { yield 1; return 2; } $g = g(); echo "a\n"; try { $g->getReturn(); } catch (Exception $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; } echo "b\n";
