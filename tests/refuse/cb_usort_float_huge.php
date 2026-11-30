<?php $a = [2, 1]; echo "a\n"; usort($a, fn($x, $y) => 1e20); echo json_encode($a), "\n"; // refused here
