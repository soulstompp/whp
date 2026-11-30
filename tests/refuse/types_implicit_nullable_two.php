<?php
echo "a\n";
function g(int $x = null, int $y = null) { return [$x, $y]; }
var_dump(g());
echo "b\n";
