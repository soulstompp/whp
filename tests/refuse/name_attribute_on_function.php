<?php
echo "a\n";
#[\Deprecated] // refused here
function f() { return 1; }
echo f(), "\n";
