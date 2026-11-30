<?php function g() { yield 1; yield 2; } $g = g(); $g->current(); $g->next(); echo "a\n"; $g->rewind(); echo "b\n";
