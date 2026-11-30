<?php $x = 1; $f = function () use ($x, $x) { return $x; }; echo "x\n"; // refused here
