<?php
function f($a) { static $a = 1; return $a; }
echo "a\n";
echo f(5), "\n";
