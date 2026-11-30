<?php
var_dump(ini_set('display_errors', 'stderr'), ini_set('error_prepend_string', '[x]'), error_reporting(E_ALL));
echo error_reporting(), " ", ini_get('error_reporting'), "\n";
ini_set('log_errors', '1');
ini_set('html_errors', '0');
include "inc/uncaught.php";
