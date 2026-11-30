<?php
function show($a) { echo json_encode($a), "\n"; }
echo "1: "; $a = [3, 1, 2]; usort($a, fn($x, $y) => $x <=> $y); show($a);
echo "2: "; $a = ['b' => 2, 'a' => 1, 'c' => 3]; usort($a, fn($x, $y) => $x <=> $y); show($a);
echo "3: "; $a = ['b' => 2, 'a' => 1, 'c' => 3]; uasort($a, fn($x, $y) => $x <=> $y); show($a);
echo "4: "; $a = ['b' => 2, 'a' => 1, 'c' => 3]; uksort($a, fn($x, $y) => strcmp($x, $y)); show($a);
echo "5: "; $a = [[1, 'a'], [0, 'b'], [1, 'c'], [0, 'd'], [1, 'e']]; usort($a, fn($x, $y) => $x[0] <=> $y[0]); show(array_column($a, 1));
echo "6: "; $a = ['p' => 1, 'q' => 0, 'r' => 1, 's' => 0]; uasort($a, fn($x, $y) => $x <=> $y); show(array_keys($a));
echo "7: "; $a = [2, 1]; usort($a, fn($x, $y) => ($x - $y) * 0.6); show($a);
echo "8: "; $a = [0.3, 0.1, 0.2]; usort($a, fn($x, $y) => $x - $y); show($a);
echo "9: "; $a = [3, 1, 2]; usort($a, fn($x, $y) => $y - $x); show($a);
echo "10: "; $a = [1, 2, 3]; usort($a, fn($x, $y) => 0); show($a);
echo "11: "; $a = [3, 1, 2]; var_dump(usort($a, fn($x, $y) => $x <=> $y));
echo "12: "; $a = []; usort($a, fn($x, $y) => 1); show($a);
echo "13: "; $a = [5]; $n = 0; usort($a, function ($x, $y) use (&$n) { $n++; return 0; }); echo $n, "\n";
echo "14: "; $a = ['10', '9', '2', '1']; usort($a, 'strcmp'); show($a);
echo "15: "; $a = ['B', 'a', 'C']; usort($a, 'strcasecmp'); show($a);
echo "16: "; $a = [3 => 'c', 1 => 'a', 2 => 'b']; uksort($a, fn($x, $y) => $y <=> $x); show($a);
echo "17: "; $a = [1.5, 1.2, 1.9, 1.1]; usort($a, fn($x, $y) => $x - $y); show($a);
echo "18: "; $a = [3, 1, 2]; usort($a, fn($x, $y) => (string) ($x <=> $y)); show($a);
echo "19: "; $a = ['x' => 2, 'y' => 1]; uasort($a, fn($x, $y) => $x <=> $y); show($a); var_dump(array_key_first($a));
echo "20: "; $a = [2, 1]; usort($a, fn($x, $y) => $x > $y ? 1.0 : -1.0); show($a);
echo "21: "; $a = [3, 1, 2, 1]; usort($a, fn($x, $y) => $x == $y ? 0 : ($x < $y ? -100 : 100)); show($a);
echo "22: "; $a = ['b', 'a']; usort($a, fn($x, $y) => [$x] <=> [$y]); show($a);
echo "23: "; $a = [[2, 'x'], [1, 'y'], [2, 'z'], [1, 'w']]; usort($a, fn($p, $q) => [$p[0], $p[1]] <=> [$q[0], $q[1]]); show($a);
echo "24: "; $a = [2, 1]; usort($a, fn($x, $y) => ($x - $y) * 1.6); show($a);
echo "25: "; $a = []; for ($i = 0; $i < 40; $i++) { $a[] = [$i % 3, $i]; } usort($a, fn($p, $q) => $p[0] <=> $q[0]); $ok = true; for ($i = 1; $i < 40; $i++) { if ($a[$i][0] == $a[$i - 1][0] && $a[$i][1] < $a[$i - 1][1]) $ok = false; } echo $ok ? "stable" : "unstable", " ", $a[0][1], ",", $a[13][1], ",", $a[14][1], "\n";
echo "26: "; $a = []; for ($i = 0; $i < 40; $i++) { $a["k$i"] = $i % 4; } uasort($a, fn($x, $y) => $y <=> $x); echo implode(",", array_slice(array_keys($a), 0, 12)), "\n";
echo "27: "; $a = [2, 1]; usort($a, fn($x, $y) => ($x - $y) * -0.6); show($a);
echo "28: "; $a = [1, 2, 3]; usort($a, fn($x, $y) => $y <=> $x); show($a);
echo "29: "; $a = [3, 1, 2]; usort($a, fn($x, $y) => $x == 1 ? -1 : ($y == 1 ? 1 : $x <=> $y)); show($a);
echo "30: "; $a = [1, 2]; usort($a, fn($x, $y) => null); show($a);
echo "36: "; $a = [1, 2]; usort($a, fn($x, $y) => "abc"); show($a);
class P { function __construct(public $n, public $s) {} static function cmp($a, $b) { return $a->n <=> $b->n; } function by($a, $b) { return strcmp($a->s, $b->s); } }
function by_len($a, $b) { return len_of($a) <=> len_of($b); }
function len_of($s) { $n = strlen($s); return $n; }
echo "37: "; $a = [new P(3, 'c'), new P(1, 'a'), new P(2, 'b')]; usort($a, 'P::cmp'); echo implode(",", array_map(fn($p) => $p->n, $a)), "\n";
echo "38: "; $a = [new P(3, 'b'), new P(1, 'c'), new P(2, 'a')]; usort($a, [new P(0, ''), 'by']); echo implode(",", array_map(fn($p) => $p->s, $a)), "\n";
echo "39: "; $a = [new P(3, 'x'), new P(1, 'y'), new P(1, 'z')]; usort($a, ['P', 'cmp']); echo implode(",", array_map(fn($p) => $p->s, $a)), "\n";
echo "40: "; $a = ['ccc', 'a', 'bb', 'dd']; usort($a, 'by_len'); show($a);
echo "41: "; $w = 10; $a = [12, 3, 9, 15]; usort($a, function ($x, $y) use ($w) { $dx = abs($x - $w); $dy = abs($y - $w); return $dx <=> $dy; }); show($a);
echo "42: "; $a = ['b' => 'x', 'a' => 'y', 'c' => 'w']; uksort($a, 'strnatcasecmp'); show($a);
echo "43: "; $a = []; for ($i = 0; $i < 256; $i++) { $a[] = ($i * 37) % 256; } usort($a, fn($x, $y) => $x <=> $y); echo $a[0], ",", $a[100], ",", $a[255], "\n";
echo "44: "; $a = [3, 1, 2]; $f = fn($x, $y) => $x <=> $y; uasort($a, $f); show($a); usort($a, $f); show($a);
echo "45: "; $a = ['k' => 4]; usort($a, fn($x, $y) => 1); show($a); $b = ['k' => 4]; uasort($b, fn($x, $y) => 1); show($b);
echo "46: "; $a = [1, 2, 3, 4]; usort($a, function ($x, $y) { $t = [$x, $y]; foreach ($t as $i => $v) { $t[$i] = $v % 2; } return $t[0] <=> $t[1] ?: $x <=> $y; }); show($a);
