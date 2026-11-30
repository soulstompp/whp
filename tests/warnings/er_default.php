<?php
// The level error_reporting starts at, from a flag or a php.ini, masks what is printed.
echo "er=", error_reporting(), " ini=", var_export(ini_get('error_reporting'), true), "\n";
$x = $undef;
$a = []; $y = $a['k'];
trigger_error("user notice");
trigger_error("user warning", E_USER_WARNING);
trigger_error("user deprecated", E_USER_DEPRECATED);
var_dump(error_get_last()['message']);
echo "end\n";
