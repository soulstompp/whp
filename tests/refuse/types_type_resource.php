<?php
function g(resource $x) { return $x; } // refused here
echo "a\n";
var_dump(g(STDIN));
echo "b\n";
