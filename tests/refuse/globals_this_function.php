<?php
function f() { $GLOBALS["this"] = 1; } // refused here
echo "a\n";
f();
echo "b\n";
