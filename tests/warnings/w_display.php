<?php
// display_errors and html_errors changed while the page runs: nowhere, on stderr, in the page,
// and in the HTML form.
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
var_dump(ini_set('display_errors', 'stderr'));
$x = $u5;
var_dump(ini_set('html_errors', '0'));
$x = $u6;
var_dump(ini_set('display_errors', '2'));
$x = $u7;
var_dump(ini_set('display_errors', 'yes'));
$x = $u8;
var_dump(ini_set('display_errors', 'off'));
$x = $u9;
var_dump(ini_set('display_errors', '1'));
var_dump(error_get_last()['message']);
echo "end\n";
