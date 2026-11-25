<?php
function f() { $n = "this"; global $$n; }
echo "a\n";
f();
echo "b\n";
