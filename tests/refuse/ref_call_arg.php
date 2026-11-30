<?php
function f(&$x) { $x = 2; }
function g() { return 1; }
echo "a\n";
f(g()); // refused here
echo "b\n";
