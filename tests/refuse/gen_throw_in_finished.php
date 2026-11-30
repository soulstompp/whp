<?php function g() { yield 1; } $g = g(); foreach ($g as $v) {} echo "a\n"; $g->throw(new Exception("late")); echo "b\n";
