<?php
$x = "G";
function f() { $n = ["x"]; global ${$n[0]}; return $x; }
echo "a\n";
echo f(), "\n";
echo "b\n";
