<?php
function g($a, $b) {}
echo "a\n";
g(...[1], 2); // refused here
