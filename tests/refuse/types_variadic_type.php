<?php
function v(int ...$xs) { return $xs; }
echo "a\n";
var_dump(v(1, "x"));
echo "b\n";
