<?php
function &f() { return 1; } // refused here
echo "a\n";
$x = f();
echo "b $x\n";
