<?php function g() { yield 1; yield 2; } $g = g(); $g->current(); echo "a\n"; $g->throw(new LogicException("thrown in")); echo "b\n";
