<?php $x = 1; $f = fn() use (&$x) => $x; echo "x\n"; // refused here
