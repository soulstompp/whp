<?php
// E_USER_ERROR a handler declines: PHP's fatal error with its trace.
function h($n, $s) { echo "h $n\n"; return false; }
set_error_handler('h');
echo "a\n";
trigger_error("e", E_USER_ERROR); // refused here
echo "not reached\n";
