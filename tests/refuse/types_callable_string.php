<?php
function c(callable $x) { return $x; } 
echo "a\n";
var_dump(c("nope"));
echo "b\n";
