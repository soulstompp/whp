<?php
function f() { $n = "this"; return $$n; }
echo "a\n";
var_dump(f());
echo "b\n";
