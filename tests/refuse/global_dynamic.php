<?php
$n = "x";
function f() { global ${"x"}; } // refused here
echo "a\n";
f();
echo "b\n";
