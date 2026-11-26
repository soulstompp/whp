<?php
function g(boolean $x) { return $x; } // refused here
echo "a\n";
var_dump(g(true));
echo "b\n";
