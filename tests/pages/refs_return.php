<?php
function &st() { static $s = 1; return $s; }
function &loc() { $v = 1; return $v; }
function &el(&$a) { return $a[0]; }
function &pass(&$x) { return $x; }
function &arr() { static $a = []; return $a; }
function &globr() { global $gv; return $gv; }
echo "1: "; $x = &st(); $x = 5; echo st(), "\n";
echo "2: "; $y = st(); $y = 7; echo st(), "\n";
echo "3: "; $l = &loc(); $l++; echo $l, "\n";
echo "4: "; $a = [1, 2]; $e = &el($a); $e = 9; echo implode(",", $a), "\n";
echo "5: "; $z = 1; $p = &pass($z); $p = 3; echo $z, "\n";
echo "6: "; $r = &arr(); $r[] = 1; $r[] = 2; echo count(arr()), "\n";
echo "7: "; $gv = 1; $g = &globr(); $g = 4; echo $gv, "\n";
echo "8: "; echo st() + 1, "\n";
echo "9: "; $q = &pass($fresh); $q = 2; var_dump($fresh);
function &cond($w) { static $a = 1, $b = 2; if ($w) { return $a; } return $b; }
echo "10: "; $c = &cond(false); $c = 20; echo cond(false), cond(true), "\n";
