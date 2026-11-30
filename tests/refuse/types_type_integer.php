<?php
function g(integer $x) { return $x; } // refused here
echo "a\n";
var_dump(g(5));
echo "b\n";
