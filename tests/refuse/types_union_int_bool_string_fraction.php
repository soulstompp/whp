<?php
function u(int|bool $x) { return $x; } // refused here
echo "a\n";
var_dump(u("5.5"));
echo "b\n";
