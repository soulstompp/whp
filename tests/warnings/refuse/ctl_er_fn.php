<?php
$old = error_reporting(E_ALL & ~E_WARNING);
var_dump($old, error_reporting(), ini_get('error_reporting'));
$x = $u1;                          // silenced
$s = "abc"; $s++;                  // refused here
var_dump(ini_set('error_reporting', (string)(E_ALL & ~E_DEPRECATED)));
var_dump(error_reporting(), ini_get('error_reporting'));
$s++;                              // silenced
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
echo "end\n";
