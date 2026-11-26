<?php
function u(int|string $x) { return $x; } // refused here
echo "a\n";
var_dump(u(1.5));
echo "b\n";
