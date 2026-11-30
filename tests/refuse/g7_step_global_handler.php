<?php
set_error_handler(function () { var_dump($GLOBALS['c'] ?? 'unset'); unset($GLOBALS['c']); });
$c++; // refused here
var_dump($c);
