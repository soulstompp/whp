<?php
function f(&$x) {}
echo "a\n";
f(1); // refused here
echo "b\n";
