<?php
function g(int $a = 1, $b) { return $a; } // refused here
echo "a\n";
var_dump(g(b: 1));
echo "b\n";
