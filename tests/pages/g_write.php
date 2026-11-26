<?php
// Writing a superglobal: by name, through $GLOBALS, through a copy; unset and re-made; a local of the name in a function.
$_GET['a'] = 1;
var_dump($GLOBALS['_GET']);
$GLOBALS['_POST']['b'] = 2;
var_dump($_POST);
$c = $GLOBALS;
$c['_COOKIE']['z'] = 3;
var_dump($_COOKIE);
function f() { $_GET['in_f'] = 1; var_dump(isset($GLOBALS['_GET']['in_f'])); }
f();
var_dump($_GET);
unset($_GET);
var_dump(isset($_GET), array_key_exists('_GET', $GLOBALS));
$_GET = 'now a string';
var_dump($_GET);
function g() { var_dump($_GET); }
g();
$argv[] = 'pushed';
var_dump($_SERVER['argv'] === $argv);
var_dump(array_keys($GLOBALS));
