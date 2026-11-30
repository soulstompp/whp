<?php function g() { yield 1; yield 2; yield 3; } $g = g(); foreach ($g as $v) { echo $v; break; } echo "\na\n"; foreach ($g as $v) { echo $v; } echo "b\n";
