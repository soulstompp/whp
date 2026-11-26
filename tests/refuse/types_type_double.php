<?php
function g(double $x) { return $x; } // refused here
echo "a\n";
var_dump(g(1.0));
echo "b\n";
