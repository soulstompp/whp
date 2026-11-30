<?php
function f() { $n = "this"; $r = &$$n; }
echo "a\n";
f();
echo "b\n";
