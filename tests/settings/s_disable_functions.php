<?php
var_dump(function_exists('strlen'), function_exists('STRTOUPPER'), function_exists('ucfirst'));
var_dump(in_array('strlen', get_extension_funcs('core')), in_array('strtoupper', get_extension_funcs('standard')), in_array('ucfirst', get_extension_funcs('standard')));
var_dump(ini_get('disable_functions'), ini_set('disable_functions', ''));
echo ucfirst("still here"), "\n";
try { echo STRTOUPPER('ab'); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo strlen("abc");
