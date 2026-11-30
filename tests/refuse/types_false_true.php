<?php
function f(false $x) { return $x; } 
echo "a\n";
var_dump(f(true));
echo "b\n";
