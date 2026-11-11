<?php
function f() { $n = "this"; return $$n; } // refused here
echo "a\n";
var_dump(f());
echo "b\n";
