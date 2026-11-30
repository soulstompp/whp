<?php
echo "a\n";
var_dump(ini_set('display_errors', '0'));
$x = $u1;
var_dump(ini_get('display_errors'));
var_dump(ini_set('display_errors', 'stderr'));
$x = $u2;
var_dump(ini_get('display_errors'));
var_dump(ini_set('display_errors', 'on'));
$x = $u3;
var_dump(ini_get('display_errors'));
var_dump(ini_set('html_errors', '1'));
$x = $u4;
var_dump(ini_set('log_errors', '1'));
$x = $u5;
var_dump(ini_set('error_log', '/dev/stdout'));
$x = $u6;
echo "end\n";
