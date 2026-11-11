<?php
$x = 1;
function inc() { global $x; $x++; }
function mk() { global $made; $made = "m" . 1; }
function arr() { global $list; $list[] = "e" . count($list ?? []); }
function str() { global $out; $out .= "s"; }
function two() { global $a, $b; $a = 1; $b = 2; }
function unb() { global $x; unset($x); $x = 500; return $x; }
function rd() { global $x; return $x; }
function chk() { global $nope; return isset($nope) ? "set" : "null"; }
function rb() { global $x; $local = 9; $x = &$local; $x = 10; }
function inner() { global $x; $x .= "i"; }
function outer() { $x = "local"; inner(); return $x; }
function g_inc() { include 'inc/global_inc.php'; }
inc(); echo "1: ", $x, "\n";
mk(); echo "2: ", $made, "\n";
arr(); arr(); arr(); echo "3: ", implode(",", $list), "\n";
for ($i = 0; $i < 4; $i++) { str(); } echo "4: ", $out, "\n";
two(); echo "5: ", $a, $b, "\n";
echo "6: ", unb(), $x, "\n";
echo "7: ", rd(), "\n";
echo "8: ", chk(); var_dump($nope);
rb(); echo "9: ", $x, "\n";
echo "10: ", outer(), $x, "\n";
global $x; echo "11: ", $x, "\n";
global $fresh; var_dump($fresh);
g_inc(); echo "12: ", $x, "\n";
$y = 1; $ry = &$y; function gy() { global $y; $y = 2; } gy(); echo "13: ", $ry, "\n";
