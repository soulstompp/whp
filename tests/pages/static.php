<?php
function cnt() { static $n = 0; return ++$n; }
function two() { static $a = 1, $b; $b .= "x"; return $a++ . $b; }
function rec($d) { static $s = 0; $s += $d; if ($d > 0) { rec($d - 1); } return $s; }
function lazy() { echo "[init]"; return 10; }
function dyn() { static $v = lazy(); return $v++; }
function arg($x) { static $first = $x; return $first; }
function unreached($w) { if ($w) { static $u = 5; } return isset($u) ? "set" : "unset"; }
function unsetit() { static $k = 0; $k++; $was = $k; unset($k); $k = 100; return $was; }
function rebindit() { static $m = 0; $m++; $was = $m; $other = 50; $m = &$other; return $was; }
function arrs() { static $l = []; $l[] = count($l); return implode(",", $l); }
function strs() { static $s = ""; $s .= "ab"; return strlen($s); }
function gl() { global $sg; static $sg = 3; return $sg++; }
function sg() { static $t = 1; global $t; return $t; }
echo "1: ", cnt(), cnt(), cnt(), "\n";
echo "2: ", two(), " ", two(), "\n";
echo "3: ", rec(3), "\n";
echo "4: ", rec(1), "\n";
echo "5: ", dyn(), dyn(), "\n";
echo "6: ", arg(1), arg(2), "\n";
echo "7: ", unreached(false), unreached(true), unreached(false), "\n";
echo "8: ", unsetit(), unsetit(), "\n";
echo "9: ", rebindit(), rebindit(), "\n";
echo "10: ", arrs(), " ", arrs(), " ", arrs(), "\n";
echo "11: "; for ($i = 0; $i < 3; $i++) { echo strs(); } echo "\n";
$sg = 99; echo "12: ", gl(), gl(), $sg, "\n";
$t = 7; echo "13: ", sg(), "\n";
static $top = 1; $top++; echo "14: ", $top, "\n";
static $top2; var_dump($top2);
function constinit() { static $c = 2 + 3, $d = [1, 2], $e = "a" . "b"; return $c . count($d) . $e; }
echo "15: ", constinit(), "\n";
function fwd() { return later(); } function later() { static $z = 0; return ++$z; }
echo "16: ", fwd(), later(), "\n";
