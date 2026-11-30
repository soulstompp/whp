<?php function g() { global $gen; yield 1; yield from $gen; } $gen = g(); echo "a\n"; foreach ($gen as $v) { echo $v, "\n"; } echo "b\n";
