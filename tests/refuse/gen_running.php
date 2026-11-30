<?php function g() { global $gen; yield 1; $gen->next(); yield 2; } $gen = g(); echo "a\n"; foreach ($gen as $v) { echo $v, "\n"; } echo "b\n";
