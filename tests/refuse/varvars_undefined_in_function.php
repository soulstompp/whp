<?php
function f() { $n = "nope"; return $$n; }
echo "a\n";
var_dump(f());
echo "b\n";
