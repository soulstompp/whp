<?php
// Closures that outlive the calls that made them: what they took, their statics, their $this.
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function made($n) { $s = str_repeat("ab", $n); $a = [$s, [$n]]; return function ($k) use ($s, $a) { return $s . $k . count($a) . $a[1][0]; }; }
echo "1: "; $f = made(3); echo $f("x"), $f("y"), "\n";
function kept() { $s = "v"; return function () use (&$s) { $s .= "w"; return $s; }; }
echo "2: "; $g = kept(); $g(); echo $g(), "\n";
echo "3: "; $h = function () { static $acc = []; $acc[] = str_repeat("z", count($acc) + 1); return implode(",", $acc); }; $h(); $h(); echo $h(), "\n";
echo "4: "; function deep($n) { $c = function ($m) use ($n) { return $m . $n; }; return $n > 0 ? deep($n - 1) . $c("-") : $c("+"); } echo deep(4), "\n";
echo "5: "; $fact = function ($n) use (&$fact) { static $calls = 0; $calls++; return $n <= 1 ? "1/$calls" : $n * (int) $fact($n - 1) . "/$calls"; }; echo $fact(4), "\n";
echo "6: "; function give() { $a = ["k" => str_repeat("q", 3)]; $f = fn() => $a["k"] . "!"; return $f; } $r = give(); echo $r(), $r(), "\n";
echo "7: "; class Box { public $f; function __construct() { $t = "box" . "ed"; $this->f = function () use ($t) { return $t; }; } } function box() { return new Box; } $b = box(); echo ($b->f)(), "\n";
echo "8: "; class P { private $p = "priv"; function getter() { return function ($x) { return $this->p . $x; }; } }
$p = new P; $gt = $p->getter(); unset($p); echo $gt("1"), "\n";
echo "9: "; $o = new D("bound"); $u = function () { return $this->n; }; $b2 = Closure::bind($u, $o, D::class); unset($o); echo $b2(), " ";
$b2 = null; echo "\n";
echo "10: "; function outer() { $x = "out"; $mk = function () use ($x) { $y = $x . "in"; return function () use ($y) { return $y; }; }; return $mk(); } $in = outer(); echo $in(), "\n";
echo "11: "; $n = 0; $inc = function () use (&$n) { $n++; return $n; }; function twice($f) { return $f() + $f(); } echo twice($inc), $n, "\n";
echo "12: "; $c1 = function () { static $s = "a"; $s .= "b"; return $s; }; $c1(); $c2 = clone $c1; $c1(); echo $c1(), $c2(), "\n";
echo "13: "; $self = function () use (&$self) { return "s"; }; $copy = $self; unset($self); echo $copy(), "\n";
echo "14: "; $arr = [function ($a) { return $a * 2; }, fn($a) => $a + 1]; $sum = 0; foreach ($arr as $k => $fn) { $sum += $fn($k + 10); } echo $sum, "\n";
echo "15: "; $q = new D("q"); $holder = [fn() => $q->n]; unset($q); echo $holder[0](), " "; $holder = null; echo "\n";
echo "16: "; function mk2() { $o = new D("m2"); return [function () use ($o) { return $o->n; }, $o]; } [$fa, $ob] = mk2(); echo $fa(), " "; $fa = null; echo "| "; $ob = null; echo "\n";
echo "17: "; $t = function () { return func_num_args() . ":" . implode("|", func_get_args()); }; echo $t(1, "b", 3.5), "\n";
echo "18: "; $w = function ($a, $b = 2) { return func_get_args(); }; echo count($w(1)), count($w(1, 5, 9)), "\n";
echo "19: "; echo call_user_func(function (...$r) { return implode(",", $r); }, 1, 2), call_user_func_array(fn($a, $b) => $a . $b, ["b" => "B", "a" => "A"]), "\n";
echo "20: "; $m = (new P)->getter(...); echo get_class($m), "\n";
echo "21: "; echo (function () { $s = str_repeat("t", 3); return fn() => $s . "!"; })()(), "\n";
echo "end\n";
