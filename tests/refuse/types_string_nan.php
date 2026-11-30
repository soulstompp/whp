<?php
function s(string $x) { return $x; } // refused here
echo "a\n";
var_dump(s(NAN));
echo "b\n";
