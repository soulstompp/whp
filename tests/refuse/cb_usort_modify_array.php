<?php $a = [3, 1, 2]; echo "a\n"; usort($a, function ($x, $y) use (&$a) { $a[] = 9; return $x <=> $y; }); echo json_encode($a), "\n"; // refused here
