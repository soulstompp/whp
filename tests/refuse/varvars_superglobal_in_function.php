<?php
function f() { $n = "_SERVER"; return $$n; } // refused here
echo "a\n";
var_dump(f());
echo "b\n";
