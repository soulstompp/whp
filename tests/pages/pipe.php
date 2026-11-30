<?php
function inc($x) { return $x + 1; }
function dbl($x) { return $x * 2; }
function tag($s) { return "<$s>"; }
function mk($n) { return fn($x) => $x * $n; }
function opt($a, $b = 10) { return $a + $b; }
function variadic(...$a) { return count($a); }
function say($label, $v) { echo "[$label]"; return $v; }
class P { static function s($x) { return "s$x"; } function i($x) { return "i$x"; } function __invoke($x) { return "inv$x"; } }
echo "1: ", 5 |> inc(...), "\n";
echo "2: ", 5 |> inc(...) |> dbl(...), "\n";
echo "3: ", 5 |> dbl(...) |> inc(...), "\n";
echo "4: ", "abc" |> strlen(...), "\n";
echo "5: ", "abc" |> 'strtoupper', "\n";
echo "6: ", 3 |> 'inc', "\n";
echo "7: ", 3 |> (fn($x) => $x * 10), "\n";
echo "8: ", 3 |> function ($x) { return $x - 1; }, "\n";
echo "9: ", 3 |> mk(4), "\n";
echo "10: ", 3 |> mk(4) |> mk(5), "\n";
echo "11: ", 3 |> opt(...), "\n";
echo "12: ", 3 |> variadic(...), "\n";
echo "13: ", 7 |> P::s(...), "\n";
echo "14: ", 7 |> (new P)->i(...), "\n";
echo "15: ", 7 |> new P, "\n";
echo "16: ", 7 |> [new P, 'i'], "\n";
echo "17: ", 7 |> ['P', 's'], "\n";
echo "18: ", 7 |> 'P::s', "\n";
echo "19: "; $f = 'dbl'; echo 4 |> $f, "\n";
echo "20: "; $f = dbl(...); echo 4 |> $f, "\n";
echo "21: ", 1 + 2 |> dbl(...), "\n";
echo "22: ", 2 * 3 |> inc(...), "\n";
echo "23: "; var_dump(6 & 3 |> inc(...));
echo "24: ", "a" . "b" |> tag(...), "\n";
echo "25: "; var_dump("1" . 2 |> inc(...));
echo "26: "; var_dump(1 |> inc(...) == 2);
echo "27: "; var_dump(2 == 1 |> inc(...));
echo "28: "; var_dump(1 |> inc(...) > 1);
echo "29: "; var_dump(null ?? 5 |> inc(...));
echo "30: "; var_dump(null |> (fn($x) => $x) ?? 'dflt');
echo "31: "; $r = 3 |> dbl(...); var_dump($r);
echo "32: "; var_dump(true && 0 |> inc(...));
echo "33: "; var_dump(1 |> inc(...) === 2 ? "y" : "n");
echo "34: "; var_dump(-2 |> abs(...));
echo "35: "; var_dump(2 ** 3 |> inc(...));
echo "36: "; var_dump(10 - 4 |> dbl(...));
echo "37: "; var_dump(1 |> inc(...) | 4);
echo "38: "; var_dump(1 << 2 |> inc(...));
echo "39: "; var_dump(6 & 3 |> inc(...));
echo "40: "; var_dump(1 |> inc(...) <=> 2);
echo "41: "; var_dump("x" |> tag(...) |> strlen(...));
echo "42: "; echo say('L', 1) |> say('R', inc(...)), "\n";
echo "43: "; echo say('L', 1) |> say('R1', inc(...)) |> say('R2', dbl(...)), "\n";
echo "44: "; $g = (function ($n) { for ($i = 0; $i < $n; $i++) yield $i; }); echo implode(",", iterator_to_array(3 |> $g)), "\n";
echo "45: "; function gen($n) { yield $n; yield $n + 1; } foreach (5 |> gen(...) as $v) echo $v; echo "\n";
echo "46: "; echo [3, 1, 2] |> (fn($a) => array_map(fn($x) => $x * 2, $a)) |> (fn($a) => implode(",", $a)), "\n";
echo "47: "; $x = 1; $x = $x |> inc(...); echo $x, "\n";
echo "48: "; echo (1 |> inc(...)) |> dbl(...), "\n";
echo "49: "; echo 1 |> (inc(...)), "\n";
echo "50: "; echo "5" |> intval(...), "\n";
echo "51: "; echo 3 |> (static fn($x) => $x * 100), "\n";
echo "52: "; echo 'a,b' |> (fn($s) => explode(',', $s)) |> count(...), "\n";
echo "53: "; var_dump(! 0 |> inc(...));
echo "54: "; $a = [1]; echo $a[0] |> inc(...), "\n";
echo "55: "; echo 1 |> inc(...) ?: "zero", "\n";
echo "56: "; var_dump(1 |> inc(...) xor true);
echo "57: "; echo 2 |> (fn($x) => fn($y) => $x + $y)(10), "\n";
echo "58: "; $v = null; echo $v ??= 4 |> inc(...); echo "|$v\n";
echo "59: "; echo 1 |> inc(...) and print "p"; echo "\n";
echo "60: "; var_dump("10" |> (fn(int $x) => $x));
echo "61: "; var_dump(1 |> inc(...) ^ 3);
echo "62: "; var_dump(print 1 |> inc(...));
echo "63: "; var_dump(5 % 3 |> inc(...));
echo "64: "; var_dump(1 |> inc(...) ? "t" : "f");
echo "65: "; var_dump(1 |> inc(...) < 3);
echo "66: "; var_dump(1 |> inc(...) && false);
echo "67: "; var_dump(-1 |> inc(...));
echo "68: "; var_dump(1 |> inc(...) ?: 9);
echo "69: "; $v = 1 |> inc(...); $w = ($v |> dbl(...)) + 1; echo $v, $w, "\n";
echo "70: "; $s = ['b', 'a']; echo $s |> (function ($a) { sort($a); return $a; }) |> (fn($a) => implode('', $a)), implode('', $s), "\n";
echo "71: "; echo say('L', 1) |> say('R1', function ($x) { echo "[c1]"; return $x + 1; }) |> say('R2', function ($x) { echo "[c2]"; return $x * 2; }), "\n";
echo "72: "; $f = function ($x) { echo "[call]"; return $x; }; echo say('L', 3) |> $f, "\n";
echo "73: "; $i = 0; $r = ($i += 1) |> (function ($x) use (&$i) { return "$x/$i"; }); echo $r, "\n";
echo "74: "; $i = 5; $r = $i |> say('R', function ($x) use (&$i) { return "$x/$i"; }); echo $r, "\n";
echo "75: "; $i = 5; $r = $i |> (function ($x) use (&$i) { $i = 99; return $x; }); echo $r, $i, "\n";
echo "76: "; $a = [1, 2]; $r = $a |> (function ($x) use (&$a) { $a[] = 3; return count($x); }); echo $r, count($a), "\n";
