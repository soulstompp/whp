<?php $a = [2, 1]; echo "a\n"; usort($a, fn($x, $y) => "abc"); echo json_encode($a), "\n";
