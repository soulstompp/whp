<?php $a = [2, 1]; echo "a\n"; usort($a, fn($x) => 1); echo json_encode($a), "\n"; // refused here
