<?php
// E_USER_ERROR no handler takes, raised after its deprecation, which the handler takes: PHP calls
// the handler before the fatal error.
set_error_handler(function ($n, $s) { echo "handled $n\n"; return true; }, E_DEPRECATED);
function g() { trigger_error("fatal", E_USER_ERROR); } // refused here
g();
