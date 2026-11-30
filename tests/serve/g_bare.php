<?php
// $GLOBALS's keys on a served page that names no superglobal, at the top and in a function.
$a = 1;
echo implode(',', array_keys($GLOBALS)), "\n";
function f() { echo implode(',', array_keys($GLOBALS)), "\n"; }
f();
