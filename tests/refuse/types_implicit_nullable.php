<?php
echo "a\n";
function g(int $x = null) { return $x; } // refused here
var_dump(g());
echo "b\n";
