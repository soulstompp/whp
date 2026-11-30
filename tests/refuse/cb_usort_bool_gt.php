<?php $a = [3, 1, 2]; echo "a\n"; usort($a, fn($x, $y) => $x > $y); echo json_encode($a), "\n"; $b = [5, 4, 6]; usort($b, fn($x, $y) => $x > $y); echo json_encode($b), "\n"; // refused here
