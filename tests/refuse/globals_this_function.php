<?php
function f() { $GLOBALS["this"] = 1; }
echo "a\n";
f();
echo "b\n";
