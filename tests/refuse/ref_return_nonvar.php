<?php
function &f() { return 1; }
echo "a\n";
$x = &f();
echo "b\n";
