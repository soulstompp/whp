<?php
// $_ENV reached only through $GLOBALS['_ENV'] and a variable variable, never by name.
var_dump(isset($GLOBALS['_ENV']));
$n = '_ENV';
var_dump(isset($$n));
var_dump(array_keys($GLOBALS));
