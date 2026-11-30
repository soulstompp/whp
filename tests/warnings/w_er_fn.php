<?php
// error_reporting() and ini_set('error_reporting') mask what is printed: a constant's name set at
// run time is not evaluated, and a change made in a function outlives the call.
$old = error_reporting(E_ALL & ~E_WARNING);
var_dump($old, error_reporting(), ini_get('error_reporting'));
$x = $u1;                          // silenced
trigger_error("d1", E_USER_DEPRECATED); // printed
var_dump(ini_set('error_reporting', (string)(E_ALL & ~E_USER_DEPRECATED)));
var_dump(error_reporting(), ini_get('error_reporting'));
trigger_error("d2", E_USER_DEPRECATED); // silenced
$x = $u2;                          // printed
var_dump(ini_set('error_reporting', 'E_ALL'));
var_dump(error_reporting(), ini_get('error_reporting'));
var_dump(error_reporting(null), error_reporting(-1), error_reporting(), ini_get('error_reporting'));
var_dump(error_reporting(0));
$x = $u3;                          // silenced
$e_l = error_get_last(); if ($e_l) { echo $e_l['file'], "\n"; unset($e_l['file']); } var_dump($e_l);
error_reporting(E_ALL);
function f() { error_reporting(E_ALL & ~E_WARNING); }
f();
$x = $u4;                          // silenced: the change outlives the call
var_dump(error_reporting());
var_dump(error_reporting("8"));
var_dump(error_reporting());
trigger_error("n1");               // E_USER_NOTICE is 1024, not 8: silenced
error_reporting(E_USER_NOTICE);
trigger_error("n2");               // printed
$a = []; $x = $a['k'];             // silenced
var_dump(ini_set('error_reporting', '12abc'), error_reporting(), ini_get('error_reporting'));
var_dump(ini_set('error_reporting', ''), error_reporting());
ini_restore('error_reporting');
var_dump(error_reporting(), ini_get('error_reporting'));
$x = $u5;                          // printed
echo "end\n";
