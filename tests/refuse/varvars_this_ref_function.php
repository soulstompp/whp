<?php
function f() { $n = "this"; $r = &$$n; } // refused here
echo "a\n";
f();
echo "b\n";
