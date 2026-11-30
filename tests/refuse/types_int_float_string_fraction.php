<?php
function i(int $x) { return $x; } // refused here
echo "a\n";
var_dump(i("5.5"));
echo "b\n";
