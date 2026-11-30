<?php function g() { yield from 5; } echo "a\n"; foreach (g() as $v) {} echo "b\n";
