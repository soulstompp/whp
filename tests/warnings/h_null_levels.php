<?php
// The handler is called for the deprecation of a null under `@` and whatever error_reporting
// says; a handler set for levels without E_DEPRECATED leaves it reported as PHP reports it.
function h($n, $s, $f, $l) { echo "h $s er=", error_reporting(), "\n"; return true; }
set_error_handler('h');
var_dump(@strlen(null));
error_reporting(E_ALL & ~E_DEPRECATED);
var_dump(strlen(null));
error_reporting(E_ALL);
set_error_handler('h', E_WARNING);
var_dump(strlen(null));
set_error_handler('h', E_ALL & ~E_DEPRECATED);
var_dump(@strlen(null));
set_error_handler('h', E_DEPRECATED);
var_dump(strlen(null), $u);
function fa($n, $s, $f, $l) { echo "fa\n"; return false; }
set_error_handler('fa');
var_dump(@strlen(null));
echo error_get_last()['message'], "\n";
error_reporting(E_ALL & ~E_DEPRECATED);
var_dump(strlen(null));
echo "end\n";
