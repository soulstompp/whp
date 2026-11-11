<?php
function f() { return 1; }
echo "a\n";
$x = &f(); // refused here
echo "b $x\n";
