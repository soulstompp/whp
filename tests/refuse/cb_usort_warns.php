<?php
echo "a\n";
$a = [['k' => 1], ['j' => 2]];
usort($a, fn($x, $y) => $x['k'] <=> $y['k']); // refused here
echo json_encode($a), "\n";
