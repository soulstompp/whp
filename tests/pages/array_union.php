<?php
// `+` of two arrays: the left's entries, then the right's under keys the left does not hold.
echo "1: "; var_dump([1, 2] + [3, 4, 5]);
echo "2: "; var_dump(['a' => 1, 2 => 'x'] + ['b' => 2, 'a' => 9, 2 => 'y', 0 => 'z']);
echo "3: "; var_dump(['n' => [1, 2]] + ['n' => [3], 'm' => [4]]);
echo "4: "; var_dump([] + [1], [1] + [], [] + []);
$a = [1]; $a += [5, 6]; echo "5: "; var_dump($a);
$x = [1, 2]; $y = $x; $y += [9, 9, 3]; echo "6: "; var_dump($x, $y);
$v = 1; $r = [&$v, 2]; $u = $r + [5, 6, 7]; $v = 100; echo "7: "; var_dump($u);
$w = 3; $q = [9 => 1] + [0 => &$w]; $w = 4; echo "8: "; var_dump($q);
$z = 1; $p = [&$z]; $s = $p + []; $s[0] = 50; echo "9: "; var_dump($z);
$z = 1; $p = [&$z]; unset($z); $s = $p + [1, 2]; $s[0] = 50; echo "10: "; var_dump($p, $s);
$t = [5 => 'a'] + [1 => 'b']; $t[] = 'c'; echo "11: "; var_dump($t);
$t = [1 => 'b'] + [7 => 'a']; $t[] = 'c'; echo "12: "; var_dump($t);
$t = [-5 => 1] + [-9 => 2]; $t[] = 3; echo "13: "; var_dump($t);
$l = [1, 2, 3]; unset($l[2]); $b = $l + ['k' => 1]; $b[] = 'x'; echo "14: "; var_dump($b);
$l = [1, 2, 3]; unset($l[2]); $b = [] + $l; $b[] = 'x'; echo "15: "; var_dump($b);
$l = [1, 2, 3]; unset($l[0]); echo "16: "; var_dump($l + [0 => 9]);
$c = ['a' => 1]; $c += $c; echo "17: "; var_dump($c);
$e = 1; $f = ['x' => &$e]; $f += ['y' => 2]; $e = 9; echo "18: "; var_dump($f);
echo "19: "; var_dump(['1' => 1] + [1 => 2], [1] == [1] + [1]);
function with($a) { return $a + ['k' => 'v']; }
$g = ['a' => 'b']; echo "20: "; var_dump(with($g), $g);
function grow() { $o = []; for ($i = 0; $i < 3; $i++) { $o += [$i => "n$i"]; } return $o; }
echo "21: "; var_dump(grow());
$h = ['k' => [1]]; $h['k'] += [5, 6]; $h['n'] = ($h['k'] += [9 => 0]); echo "22: "; var_dump($h);
$m = [1, 2]; foreach ($m as $i => $n) { $m += [$i + 5 => $n]; } echo "23: "; var_dump($m);
echo "24: ", count([1, 2] + [3, 4, 5, 6]), "\n";
