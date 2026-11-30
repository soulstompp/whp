<?php
function b(bool $x) { return $x; } // refused here
echo "a\n";
var_dump(b(NAN));
echo "b\n";
