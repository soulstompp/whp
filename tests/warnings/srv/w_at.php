<?php
// `@` on an expression, a call and an include: what its operand raises is kept out of the page
// and recorded, error_reporting() reads the level and 4437 inside it, and leaving it, through a
// throw too, brings the level back unless the operand set another.
function warns() { echo "in warns: er=", error_reporting(), " ini=", var_export(ini_get('error_reporting'), true), "\n"; return $inner_undef; }
function inner_at() { return @$deep; }
$a = [];
$x = @$a['k'];
echo "1 er=", error_reporting(), "\n";
$e_l = error_get_last(); if ($e_l) { echo $e_l['file'], "\n"; unset($e_l['file']); } var_dump($e_l);
$x = @warns();
echo "2 er=", error_reporting(), "\n";
$x = @(1 + $u);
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
error_reporting(E_ALL);
function sets_ini() { ini_set('error_reporting', '30711'); }
@sets_ini();
echo "9 er=", error_reporting(), " ini=", ini_get('error_reporting'), "\n";
function sets_same() { error_reporting(4437); }
error_reporting(E_ALL);
@sets_same();
echo "10 er=", error_reporting(), "\n";
$x = inner_at();
echo @$a['k'] ?? 'dflt', "\n";
var_dump(error_get_last()['message']);
$x = @$undef_var;
function nest() { return @(@$q . $r); }
nest();
echo "11 er=", error_reporting(), "\n";
var_dump(error_get_last()['message']);
class D { function __destruct() { echo "dtor er=", error_reporting(), "\n"; $x = $in_dtor; } }
function th() { $d = new D; throw new Exception("y"); }
try { $x = @th(); } catch (Exception $e) { echo "caught er=", error_reporting(), "\n"; }
function inner() { try { $q = @(throw new Exception("z")); } catch (Exception $e) { echo "inner er=", error_reporting(), "\n"; } return $zz; }
$r = @inner();
echo "12 er=", error_reporting(), "\n";
$r = inner();
echo "end\n";
