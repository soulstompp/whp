<?php $a = [3, 1, 2]; echo "a\n"; usort($a, fn($x, $y) => $x < $y); echo json_encode($a), "\n"; // refused here
