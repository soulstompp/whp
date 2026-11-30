<?php
// $_ENV named only in an included page, read before and after the include.
var_dump(array_keys($GLOBALS));
include __DIR__ . '/inc/inc_env.php';
var_dump(array_keys($GLOBALS));
