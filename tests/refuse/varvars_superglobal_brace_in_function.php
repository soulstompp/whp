<?php
function f() { return gettype(${"_SERVER"}); }
echo "a\n";
var_dump(f());
echo "b\n";
