<?php
function &loc() { $v = 1; return $v; }
function &el(&$a) { return $a[0]; }
function &pass(&$x) { return $x; }
echo "3: "; $l = &loc(); $l++; echo $l, "\n";
echo "4: "; $a = [1, 2]; $e = &el($a); $e = 9; echo implode(",", $a), "\n";
echo "5: "; $z = 1; $p = &pass($z); $p = 3; echo $z, "\n";
echo "9: "; $q = &pass($fresh); $q = 2; var_dump($fresh);
