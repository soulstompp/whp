<?php
const C = "a";
function g(int $x = C) { return $x; } 
echo "a\n";
var_dump(g());
echo "b\n";
