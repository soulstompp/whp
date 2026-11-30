<?php
// error_get_last() after an E_USER_ERROR a handler took: PHP keeps its trace under `trace`.
set_error_handler(function ($n, $s) { echo "handled $n\n"; return true; }, E_USER_ERROR);
function g($a) { trigger_error("taken", E_USER_ERROR); }
g([1]);
echo implode(",", array_keys(error_get_last())), "\n"; // refused here
