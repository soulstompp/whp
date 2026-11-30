<?php
// ignore_repeated_errors: a message the same as the last one recorded, from the same file and
// line, is neither shown nor logged; the last one recorded is error_get_last()'s, silenced or
// not, and none once cleared or taken by a handler.
function f() { return $u; }
f(); f();
echo "a\n";
f(); echo "x"; f();
echo "\n--- silenced between\n";
f(); @f(); f();
echo "--- cleared between\n";
f(); error_clear_last(); f();
echo "--- another between, silenced\n";
f(); $y = @$v; f();
echo "--- a handler between\n";
function h($n, $s) { echo "h\n"; return true; }
f(); set_error_handler('h'); f(); restore_error_handler(); f();
echo "--- a handler declining\n";
function g($n, $s) { echo "g\n"; return false; }
set_error_handler('g'); f(); f(); restore_error_handler();
echo "--- masked\n";
error_clear_last();
f(); error_reporting(0); f(); error_reporting(E_ALL); f();
echo "--- display off between\n";
error_clear_last();
f(); ini_set('display_errors', '0'); f(); ini_set('display_errors', '1'); f();
echo "--- another line, the same text\n";
$x = $w;
$x = $w;
echo "--- logged\n";
ini_set('log_errors', '1');
f(); f(); $x = $w; $x = $w;
ini_set('display_errors', '0');
f(); f();
echo "end\n";
