<?php
function f() { $n = "GLOBALS"; return $$n; }
echo "a\n";
var_dump(f());
echo "b\n";
