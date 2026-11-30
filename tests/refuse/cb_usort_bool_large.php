<?php $a = []; for ($i = 0; $i < 30; $i++) { $a[] = ($i * 7) % 30; } echo "a\n"; usort($a, fn($x, $y) => $x > $y); echo implode(",", $a), "\n"; // refused here
