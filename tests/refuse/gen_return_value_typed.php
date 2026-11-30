<?php function g(): Generator { yield 1; return "s"; } $g = g(); foreach ($g as $v) {} echo $g->getReturn(), "\n";
