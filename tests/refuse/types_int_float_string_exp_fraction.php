<?php
function i(int $x) { return $x; } // refused here
echo "a\n";
var_dump(i("1e-1"));
echo "b\n";
