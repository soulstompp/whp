<?php
function f() { global $a; static $a = 1; return $a; }
$a = 9;
echo f(), $a, "\n";
