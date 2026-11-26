<?php
echo "a\n";
function g(int $a = 1, $b) { return $a; } // refused here
var_dump(g(2, 1));
echo "b\n";
