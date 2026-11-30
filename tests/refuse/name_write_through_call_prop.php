<?php
echo "a\n";
function f() { static $o; return $o ??= new stdClass; }
f()->a = 1; // refused here
echo f()->a, "\n";
