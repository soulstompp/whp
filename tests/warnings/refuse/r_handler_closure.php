<?php
// A closure as the error handler, a callable whp runs once 8b is on its line.
echo "a\n";
set_error_handler(fn($n, $s) => print("arrow $n\n"));
$x = $u;
