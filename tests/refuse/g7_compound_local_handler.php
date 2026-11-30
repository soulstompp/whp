<?php
// A function's own variable the handler cannot reach: PHP's bytes.
set_error_handler(function ($n, $s) { echo "Err: $s\n"; });
function f() { $c -= 1; $d .= "x"; $e++; var_dump($c, $d, $e); }
f();
