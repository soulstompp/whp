<?php
function f() { $n = "this"; global $$n; } // refused here
echo "a\n";
f();
echo "b\n";
