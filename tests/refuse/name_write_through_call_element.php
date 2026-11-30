<?php
echo "a\n";
function f() { return [1, 2]; }
f()[0] = 3; // refused here
echo "b\n";
