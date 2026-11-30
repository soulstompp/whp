<?php
echo "a\n";
function g(int|string $x = null) { return $x; }
var_dump(g());
echo "b\n";
