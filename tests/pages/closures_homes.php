<?php
// Objects and references closures hold, moved as their holders move.
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
echo "1: "; function two() { $o = new D("two"); $a = function () use ($o) { return $o->n . "a"; }; $b = function () use ($o) { return $o->n . "b"; }; return [$a, $b]; } [$x, $y] = two(); echo $x(), $y(), " "; $x = null; echo "| "; $y = null; echo "\n";
echo "2: "; function arr() { $list = [new D("e0"), new D("e1")]; return fn($i) => $list[$i]->n; } $g = arr(); echo $g(1), $g(0), " "; $g = null; echo "\n";
echo "3: "; function nest() { $o = new D("nest"); return function () use ($o) { return function () use ($o) { return $o->n; }; }; } $n1 = nest(); $n2 = $n1(); $n1 = null; echo $n2(), " "; $n2 = null; echo "\n";
echo "4: "; function &statv() { static $s = "st"; return $s; } $r = &statv(); $r .= "!"; echo statv(), "\n";
echo "5: "; $cl = function () { static $o; $o = new D("so"); return $o; }; $held = $cl(); $cl = null; echo $held->n, " "; $held = null; echo "\n";
echo "6: "; function refs() { $v = ["k" => new D("rv")]; $f = function () use (&$v) { return $v["k"]->n; }; return $f; } $rf = refs(); echo $rf(), " "; $rf = null; echo "\n";
echo "7: "; $shared = new D("sh"); $f1 = function () use ($shared) { return 1; }; $f2 = function () use ($shared) { return 2; }; unset($shared); $f1 = null; echo "f1 "; $f2 = null; echo "\n";
echo "8: "; function maker() { $p = new D("p"); return [function () use ($p) { return $p; }, 9]; } [$mk, $nine] = maker(); $pp = $mk(); $mk = null; echo $pp->n, $nine, " "; $pp = null; echo "\n";
echo "9: "; class H { public $cb; } function hold() { $h = new H; $o = new D("held"); $h->cb = function () use ($o) { return $o->n; }; return $h; } $hh = hold(); echo ($hh->cb)(), " "; $hh = null; echo "\n";
echo "10: "; $acc = function ($x) { static $all = []; $all[] = $x; return count($all); }; function feed($f) { $s = str_repeat("f", 4); return $f($s); } feed($acc); echo feed($acc), "\n";
echo "11: "; $byref = function (&$z) { $z = new D("z"); }; function call_it($f) { $f($local); return $local; } $zz = call_it($byref); echo $zz->n, " "; $zz = null; echo "\n";
echo "12: "; $outer = function () { $o = new D("in"); $inner = fn() => $o; return $inner(); }; $got = $outer(); echo $got->n, " "; $got = null; echo "\n";
echo "13: "; $keep = 5; $tmp = function () use (&$keep) { return $keep; }; $tmp = null; $keep++; echo $keep, "\n";
echo "14: "; function bump() { $v = 1; $g = function () use (&$v) { $v++; }; $g(); $g = null; return $v; } echo bump(), "\n";
echo "end\n";
