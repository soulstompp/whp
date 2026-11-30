<?php
echo "a\n";
function g(int|string $x = null) { return $x; } // refused here
var_dump(g());
echo "b\n";
