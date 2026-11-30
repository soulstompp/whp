<?php
var_dump(ini_get('fatal_error_backtraces'));
var_dump(ini_set('fatal_error_backtraces', 'off'));
var_dump(ini_get('fatal_error_backtraces'));
function f() { throw new LogicException("still traced"); }
try { f(); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
function g($n) { trigger_error("untraced $n", E_USER_ERROR); }
g(1);
