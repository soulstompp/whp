<?php
echo "before\n";
function f(...$a) { return count($a); }
echo f(1, 2), "\n";
echo f(, 2), "\n";
