<?php
function i(int $x) { return $x; } // refused here
echo "a\n";
var_dump(i(1.5));
var_dump(str_repeat("a", 1.5));
echo "b\n";
