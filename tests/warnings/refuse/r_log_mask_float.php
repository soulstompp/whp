<?php
// set_error_handler() given its levels as a float, which PHP deprecates and truncates.
function h($n, $s) { return true; }
echo "a\n";
set_error_handler('h', 1.5); // refused here
