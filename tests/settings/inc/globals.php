<?php
// The superglobals a request has made, and what of the environment they hold.
echo implode(",", array_keys($GLOBALS)), "\n";
echo "SERVER ", count($_SERVER) > 0 ? "made" : "empty", " X ", var_export(isset($_SERVER['X']), true), " argv ", var_export(isset($_SERVER['argv']), true), "\n";
echo "ENV ", count($_ENV), " X ", var_export(isset($_ENV['X']), true), "\n";
echo "REQUEST ", json_encode($_REQUEST), " GET ", count($_GET), " FILES ", count($_FILES), "\n";
echo implode(",", array_keys($GLOBALS)), "\n";
var_dump(ini_get('variables_order'), ini_set('variables_order', 'GP'), ini_get('auto_globals_jit'));
