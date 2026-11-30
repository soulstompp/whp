<?php
function f() { $n = "_SERVER"; return $$n; }
echo "a\n";
var_dump(f());
echo "b\n";
