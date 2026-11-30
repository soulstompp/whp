<?php
function show($a) { echo json_encode($a), "\n"; }
echo "30: "; $a = [1, 2]; usort($a, fn($x, $y) => null); show($a);
echo "31: "; $a = [2, 1]; usort($a, fn($x, $y) => "1.9"); show($a); // refused here
echo "32: "; $a = [2, 1]; usort($a, fn($x, $y) => [1]); show($a);
