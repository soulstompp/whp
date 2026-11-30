<?php
echo "a\n";
$a = [[2], [1]];
try { usort($a, fn($x, $y) => strlen($x) <=> strlen($y)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; } // refused here
echo json_encode($a), "\n";
