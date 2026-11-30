<?php
// A handler that takes fewer arguments than it is given, in a trace. // refused at line 3
function typed(string $n, int $s) { echo "typed\n"; return true; }
set_error_handler('typed');
echo "a\n";
try { $x = $u; } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
