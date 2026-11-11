<?php
function f() { return gettype(${"_SERVER"}); } // refused here
echo "a\n";
var_dump(f());
echo "b\n";
