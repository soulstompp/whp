<?php
function f() { $n = "x"; static $$n; } // refused here
echo "a\n";
echo "b\n";
