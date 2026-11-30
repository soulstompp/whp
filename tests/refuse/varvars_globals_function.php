<?php
function f() { $n = "GLOBALS"; return $$n; } // refused here
echo "a\n";
var_dump(f());
echo "b\n";
