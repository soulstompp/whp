<?php
var_dump(ini_get('fatal_error_backtraces'));
var_dump(ini_set('fatal_error_backtraces', '1'));
ini_restore('fatal_error_backtraces');
var_dump(ini_get('fatal_error_backtraces'));
var_dump(ini_set('fatal_error_backtraces', 'yes'));
function g($n) { trigger_error("traced $n", E_USER_ERROR); }
g(1);
