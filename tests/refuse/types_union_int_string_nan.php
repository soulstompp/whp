<?php
function u(int|string $x) { return $x; }
echo "a\n";
var_dump(u(NAN));
echo "b\n";
