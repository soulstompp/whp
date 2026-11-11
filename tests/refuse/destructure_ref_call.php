<?php
function f() { return [1]; }
echo "a\n";
[&$a] = f(); // refused here
var_dump($a);
echo "b\n";
