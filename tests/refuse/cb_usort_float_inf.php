<?php $a = [2, 1]; echo "a\n"; usort($a, fn($x, $y) => INF); echo json_encode($a), "\n"; $b = [2, 1]; usort($b, fn($x, $y) => -INF); echo json_encode($b), "\n"; // refused here
