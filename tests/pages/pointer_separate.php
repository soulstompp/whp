<?php
function v($x) { return var_export($x, true); }
function past(&$x) { end($x); next($x); }
echo "1: "; $a = [1, 2, 3]; past($a); $b = $a; echo v(current($b)), " ", v(key($b)), "\n";
echo "2: "; $a = [1, 2, 3]; past($a); $b = $a; $b[0] = 9; echo v(current($b)), " ", v(current($a)), "\n";
echo "3: "; $a = [1, 2, 3]; past($a); $b = $a; $b[] = 4; echo v(current($b)), " ", v(current($a)), "\n";
echo "4: "; $a = [1, 2, 3]; past($a); $b = $a; $a[] = 4; echo v(current($a)), " ", v(current($b)), "\n";
echo "5: "; $a = [1, 2, 3]; past($a); $b = $a; unset($b[0]); echo v(current($b)), "\n";
echo "6: "; $a = [1, 2, 3]; past($a); $a[] = 4; echo v(current($a)), "\n";
echo "7: "; $a = [1, 2, 3]; prev($a); $b = $a; $b[0] = 9; echo v(current($b)), "\n";
echo "8: "; $a = [1, 2, 3]; prev($a); $a[0] = 9; echo v(current($a)), "\n";
echo "9: "; $a = [1, 2, 3]; past($a); $a[0] = 9; echo v(current($a)), " "; $a[] = 4; echo v(current($a)), "\n";
echo "10: "; $a = [1, 2, 3]; unset($a[0]); past($a); $a[] = 4; echo v(current($a)), " ", v(key($a)), "\n";
echo "11: "; $a = [1, 2, 3]; unset($a[0]); past($a); $b = $a; $b[] = 4; echo v(current($b)), " ", v(key($b)), "\n";
echo "12: "; $a = [1, 2, 3]; unset($a[0]); next($a); $b = $a; $b[] = 4; echo v(current($b)), " ", v(key($b)), "\n";
echo "13: "; $a = [1, 2, 3]; unset($a[1]); next($a); $b = $a; $b[] = 4; echo v(current($b)), " ", v(key($b)), "\n";
echo "14: "; $a = ['a' => 1, 'b' => 2]; past($a); $b = $a; $b['c'] = 3; echo v(current($b)), " ", v(key($b)), "\n";
echo "15: "; $a = ['a' => 1, 'b' => 2]; past($a); $a['c'] = 3; echo v(current($a)), " ", v(key($a)), "\n";
echo "16: "; function f16($x) { $x[] = 9; return v(current($x)); } $a = [1, 2]; past($a); echo f16($a), "\n";
echo "17: "; function f17($x) { $x[] = 9; return v(current($x)); } $a = [1, 2]; next($a); echo f17($a), "\n";
echo "18: "; $a = [1, 2, 3]; past($a); $b = $a; next($b); echo v(current($b)), " "; $b[] = 4; echo v(current($b)), "\n";
echo "19: "; $a = [1, 2, 3]; past($a); $b = $a; reset($b); echo v(current($b)), " ", v(current($a)), "\n";
echo "20: "; $a = [1, 2, 3]; past($a); $b = $a; end($b); echo v(current($b)), " ", v(current($a)), "\n";
echo "21: "; $a = [1, 2, 3]; past($a); $b = $a; prev($b); echo v(current($b)), "\n";
echo "22: "; $a = []; $b = $a; $b[] = 1; echo v(current($b)), "\n";
echo "23: "; $a = [1]; past($a); $b = $a; array_push($b, 2); echo v(current($b)), "\n";
echo "24: "; $a = [1, 2, 3]; past($a); $b = $a; $b[1] = 2; echo v(current($b)), "\n";
echo "25: "; $a = [1, 2, 3]; past($a); $r = &$a; $r[] = 4; echo v(current($a)), "\n";
echo "26: "; $a = [1, 2, 3]; past($a); $b = &$a; $c = $b; $c[] = 4; echo v(current($c)), "\n";
echo "27: "; $a = [1, 2, 3]; past($a); $a2 = [$a]; $a2[0][] = 4; echo v(current($a2[0])), "\n";
echo "28: "; $a = [1, 2, 3]; past($a); $b = $a; unset($a); $b[] = 4; echo v(current($b)), "\n";
echo "29: "; $a = [1, 2, 3]; past($a); $b = $a; $b = $b; $b[] = 4; echo v(current($b)), "\n";
echo "30: "; $a = [1, 2, 3]; past($a); $b = $a; $b[2] = 3; echo v(current($b)), " "; $b[] = 4; echo v(current($b)), "\n";
