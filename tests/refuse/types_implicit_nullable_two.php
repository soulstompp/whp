<?php
echo "a\n";
function g(int $x = null, int $y = null) { return [$x, $y]; } // refused here
var_dump(g());
echo "b\n";
