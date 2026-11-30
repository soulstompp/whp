<?php function g() { yield 1; yield 2; } $g = g(); foreach ($g as $v) { echo $v; } echo "\na\n"; foreach ($g as $v) { echo $v; } echo "b\n";
