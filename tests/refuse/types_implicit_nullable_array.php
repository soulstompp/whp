<?php
echo "a\n";
function g(array $x = null) { return $x; } // refused here
var_dump(g());
echo "b\n";
