<?php
// Closures made in loops, and recursion through closures.
echo "6: "; $fs = []; foreach ([5, 6, 7] as $k => $v) { $fs[$k] = function () use ($k, $v) { return "$k$v"; }; } echo $fs[1](), "\n";
echo "7: "; $fact = function ($n) use (&$fact) { return $n <= 1 ? 1 : $n * $fact($n - 1); }; echo $fact(5), "\n";
echo "8: "; $fib = function ($n) use (&$fib) { return $n < 2 ? $n : $fib($n - 1) + $fib($n - 2); }; echo $fib(15), "\n";
echo "9: "; $f = function ($n) use (&$f) { return $n; }; $g = $f; $f = fn($n) => "replaced"; echo $g(1), "\n";
echo "10: "; $f = function ($n) use (&$f) { return $n == 0 ? "done" : $f($n - 1); }; $g = $f; $f = fn($n) => "replaced"; echo $g(2), "\n";
echo "11: "; $count = function ($n) { $self = function ($n) use (&$self) { return $n == 0 ? 0 : 1 + $self($n - 1); }; return $self($n); }; echo $count(100), "\n";
echo "12: "; $y = fn($f) => (fn($x) => $x($x))(fn($x) => $f(fn($v) => $x($x)($v))); $fac = $y(fn($r) => fn($n) => $n <= 1 ? 1 : $n * $r($n - 1)); echo $fac(6), "\n";
echo "13: "; $acc = []; $add = function ($v) use (&$acc) { $acc[] = $v; return count($acc); }; foreach ([1, 2, 3] as $v) { $add($v); } echo implode(",", $acc), "\n";
echo "14: "; $i = 10; for ($i = 0; $i < 2; $i++) {} $f = fn() => $i; echo $f(), "\n";
echo "15: "; $fs = []; $i = 0; while ($i < 3) { $fs[] = function () use ($i) { return $i * 10; }; $i++; } echo $fs[2](), "\n";
echo "17: "; $c = 0; $f = function () use (&$c) { $c++; }; for ($i = 0; $i < 5; $i++) $f(); echo $c, "\n";
echo "18: "; $make = function () { $n = 0; return [function () use (&$n) { return ++$n; }, function () use (&$n) { return $n; }]; }; [$inc, $get] = $make(); $inc(); $inc(); echo $get(), "\n";
echo "19: "; $walk = function ($a) use (&$walk) { $s = 0; foreach ($a as $v) { $s += is_array($v) ? $walk($v) : $v; } return $s; }; echo $walk([1, [2, [3, 4]], 5]), "\n";
echo "20: "; $fs = []; foreach ([1, 2] as &$r) { $fs[] = function () use ($r) { return $r; }; } unset($r); echo $fs[0](), $fs[1](), "\n";
