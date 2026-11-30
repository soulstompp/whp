<?php
echo "a\n";
function g($a = null, $b) { return $a; } // refused here
var_dump(g(null, 1));
echo "b\n";
