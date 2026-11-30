<?php
// What a handler raises itself PHP reports, as no handler is set while it runs; its answer
// decides only false; a handler given four arguments takes those it names.
function h($n, $s, $f, $l) { echo "h: $n [$s] $l\n"; $x = $inner; echo "h after inner\n"; return true; }
set_error_handler('h');
$x = $u1;
$e = error_get_last();
echo $e['message'], " ", $e['line'], "\n";
echo "--- false under a mask\n";
function g($n, $s) { echo "g: [$s]\n"; return false; }
set_error_handler('g');
error_reporting(E_ALL & ~E_WARNING);
$x = $u2;
var_dump(error_get_last()['message']);
error_reporting(E_ALL);
$x = @$u3;
var_dump(error_get_last()['message']);
echo "--- answers\n";
function rv0($n, $s) { echo "rv0\n"; return 0; }
function rvs($n, $s) { echo "rvs\n"; return ""; }
function rvn($n, $s) { echo "rvn\n"; return null; }
function rvf($n, $s) { echo "rvf\n"; return "false"; }
set_error_handler('rv0'); $x = $u4;
set_error_handler('rvs'); $x = $u5;
set_error_handler('rvn'); $x = $u6;
set_error_handler('rvf'); $x = $u7;
echo "--- none named\n";
function none() { echo "none, ", func_num_args(), "\n"; }
set_error_handler('none'); $x = $u8;
echo "--- in a function, a loop and an expression\n";
function one($n, $s) { echo "[$s]"; return true; }
set_error_handler('one');
function f($a) { return $a . $u9; }
echo f("x"), "\n";
for ($i = 0; $i < 3; $i++) { echo $i, $nope, "\n"; }
echo "a" . $v1 . "b" . $v2 . "c\n";
$arr = [];
echo $arr['k'] ?? "dflt", "|", @$arr['k2'], "|", $arr['k3'], "\n";
echo "--- five\n";
function five($a, $b, $c, $d, $e) { echo "five\n"; return true; }
set_error_handler('five');
try { $x = $u10; } catch (ArgumentCountError $e) { echo get_class($e), ": ", $e->getMessage(), " line ", $e->getLine(), "\n"; }
echo "end\n";
