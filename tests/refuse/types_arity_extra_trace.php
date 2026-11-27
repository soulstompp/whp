<?php
function two(int $a, int $b) { return $a + $b; } // refused here
echo "a\n";
try { var_dump(two(1, "x", 3)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
