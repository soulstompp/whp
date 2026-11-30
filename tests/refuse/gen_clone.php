<?php function g() { yield 1; } $g = g(); echo "a\n"; $h = clone $g; echo "b\n";
