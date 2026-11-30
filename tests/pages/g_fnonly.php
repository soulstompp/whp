<?php
// $_ENV named only inside a function body.
function f() { return count($_ENV); }
var_dump(array_keys($GLOBALS));
var_dump(f() > 0);
