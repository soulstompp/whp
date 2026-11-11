<?php
function f() { global $a; static $a = 1; return $a; } // refused here
$a = 9;
echo f(), $a, "\n";
