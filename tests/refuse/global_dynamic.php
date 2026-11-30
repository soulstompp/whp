<?php
$n = "x";
function f() { global ${"x"}; }
echo "a\n";
f();
echo "b\n";
