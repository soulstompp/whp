<?php
function f() { $n = "nope"; return $$n; } // refused here
echo "a\n";
var_dump(f());
echo "b\n";
