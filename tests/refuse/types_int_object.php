<?php
function i(int $x) { return $x; } 
echo "a\n";
var_dump(i(new stdClass));
echo "b\n";
