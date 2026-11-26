<?php
// $GLOBALS's keys on a page that names no superglobal.
$a = 1;
var_dump(array_keys($GLOBALS));
function f() { var_dump(array_keys($GLOBALS)); }
f();
