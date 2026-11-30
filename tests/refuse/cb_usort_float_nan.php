<?php $a = [2, 1]; echo "a\n"; usort($a, fn($x, $y) => NAN); echo json_encode($a), "\n"; // refused here
