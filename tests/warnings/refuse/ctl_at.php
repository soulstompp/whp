<?php
function warns() { echo "in warns: er=", error_reporting(), "\n"; return $inner_undef; }
function inner_at() { return @$deep; }
$a = [];
$x = @$a['k'];
echo "1 er=", error_reporting(), "\n";
$e_l = error_get_last(); if ($e_l) { echo $e_l['file'], "\n"; unset($e_l['file']); } var_dump($e_l);
$x = @warns();
echo "2 er=", error_reporting(), "\n";
$x = @(1 + $u);
@include 'nope.php'; // refused here
echo "3\n";
$r = @include 'inc/w_inc.php';
var_dump($r);
$x = @$a['k'] . $a['k2'];
echo "4\n";
$e = @error_reporting();
var_dump($e);
error_reporting(E_WARNING);
$x = @$a['z'];
echo "5 er=", error_reporting(), "\n";
var_dump(@error_reporting());
error_reporting(E_ALL);
try { @undefined_fn(); } catch (Error $e) { echo "caught: ", $e->getMessage(), "\n"; }
echo "6 er=", error_reporting(), "\n";
function thrower() { error_reporting(E_ALL & ~E_NOTICE); throw new Exception("x"); }
try { @thrower(); } catch (Exception $e) { echo "7 er=", error_reporting(), "\n"; }
error_reporting(E_ALL);
function changes() { error_reporting(E_ALL & ~E_DEPRECATED); }
@changes();
echo "8 er=", error_reporting(), "\n";
$x = inner_at();
$s = @(string)NAN;
echo @$a['k'] ?? 'dflt', "\n";
$x = @$undef_var;
@$undef_var2->prop;
echo "end\n";
