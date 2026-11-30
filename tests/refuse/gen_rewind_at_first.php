<?php function g() { yield 1; yield 2; } $g = g(); $g->current(); echo "a\n"; $g->rewind(); echo $g->current(), "\n"; echo "b\n";
