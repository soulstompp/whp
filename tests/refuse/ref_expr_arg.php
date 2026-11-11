<?php
function f(&$x) {}
echo "a\n";
f($y = 3); // refused here
echo "b\n";
