<?php function g() { yield 1; } $g = g(); foreach ($g as $v) {} echo "a\n"; var_dump($g->send(5)); var_dump($g->current()); $g->next(); echo "b\n";
