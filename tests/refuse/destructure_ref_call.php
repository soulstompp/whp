<?php
function f() { return [1]; }
echo "a\n";
[&$a] = f();
var_dump($a);
echo "b\n";
