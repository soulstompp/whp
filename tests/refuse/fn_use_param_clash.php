<?php $x = 1; $f = function ($x) use ($x) { return $x; }; echo "x\n"; // refused here
