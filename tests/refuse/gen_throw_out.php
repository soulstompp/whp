<?php function g() { yield 1; throw new RuntimeException("boom"); yield 2; } echo "a\n"; foreach (g() as $v) { echo $v, "\n"; } echo "b\n";
