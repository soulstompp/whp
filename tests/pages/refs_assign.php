<?php
echo "1: "; $a = 1; $b = &$a; $b = 2; echo $a, $b, "\n";
echo "2: "; $a = 1; $b = &$a; $a = 3; echo $a, $b, "\n";
echo "3: "; $a = 1; $b = &$a; unset($b); $b = 9; echo $a, $b, "\n";
echo "4: "; $a = 1; $b = &$a; unset($a); echo $b, isset($a) ? "set" : "unset", "\n";
echo "5: "; $a = 1; $c = 7; $b = &$a; $b = &$c; $b = 8; echo $a, $c, "\n";
echo "6: "; $r = &$undef; var_dump($r, $undef, isset($undef));
echo "7: "; $a = 1; $b = &$a; $b++; $b .= "x"; $b .= "y"; echo $a, "\n";
echo "8: "; $a = [1, 2]; $b = &$a; $b[] = 3; echo count($a), "\n";
echo "9: "; $a = [1, 2]; $b = &$a; $c = $a; $b[] = 3; echo count($a), count($c), "\n";
echo "10: "; $a = "s"; $b = &$a; $c = &$b; $c = "t"; echo $a, $b, $c, "\n";
echo "11: "; $a = 1; $b = &$a; $b += 4; $b *= 2; $b -= 1; echo $a, "\n";
echo "12: "; $a = 1; $b = &$a; $b = &$b; $b = 5; echo $a, "\n";
echo "13: "; $x = 1; $y = &$x; $z = $y; $z = 2; echo $x, $y, $z, "\n";
echo "14: "; $a = null; $b = &$a; $b[] = 1; echo count($a), "\n";
echo "15: "; $a = 1; $b = &$a; echo $a === $b ? "same" : "differ", "\n";
echo "16: "; $s = ""; $t = &$s; for ($i = 0; $i < 5; $i++) { $t .= $i; } echo $s, "\n";
echo "17: "; $a = 1; $b = &$a; $b = $b + 1; echo $a, "\n";
echo "18: "; $a = 1; $b = &$a; $a = &$c; $a = 5; echo $b, var_export($c, true), "\n";
