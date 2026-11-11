<?php
// A returning call lets its variables go in the order PHP numbers them: parameters first, then
// as the code names them (a loop's condition after its body, a foreach's value before its key,
// a list's value before its places), then those made by name in the order made, then $this.
class X { public $n = 0; }
function ids() { $o = [new X, new X, new X, new X, new X]; foreach ($o as $x) { var_dump($x); } }
function f1() { $b = new X; $a = new X; $z = new X; $m = new X; }
function f2() { isset($m); $b = new X; $m = new X; $a = new X; }
function f3($p = null, $q = null) { $a = new X; $p = new X; $q = new X; }
function f4() { $a = new X; unset($a); $b = new X; $a = new X; }
function f5() { for ($i = 0; $i < 1; $i++) { $in = new X; } $out = new X; if (true) { $blk = new X; } $i = new X; }
function f6() { foreach ([1] as $k => $v) {} $v = new X; $k = new X; $w = new X; }
function f7() { $j = 0; while ($j < 1) { $w = new X; $j++; } $u = new X; $j = new X; }
function f8() { $n = "q"; $k = "r"; $$n = new X; $$k = new X; unset($$n); $$n = new X; $a = new X; }
function f9($p, &$r, $q = 5) { $l = new X; $r = new X; $p = new X; $q = new X; }
function f10() { f9(null, $y); $z = new X; }
function f11() { $a = [$b = new X, new X]; [$c, $d] = [new X, new X]; }
class M { function m($a) { $b = new X; $a = new X; $c = new X; } }
function f12() { (new M)->m(1); }
echo "f1:\n"; f1(); ids(); echo "f2:\n"; f2(); ids(); echo "f3:\n"; f3(); ids(); echo "f4:\n"; f4(); ids();
echo "f5:\n"; f5(); ids(); echo "f6:\n"; f6(); ids(); echo "f7:\n"; f7(); ids(); echo "f8:\n"; f8(); ids();
echo "f10:\n"; f10(); ids(); echo "f11:\n"; f11(); ids(); echo "f12:\n"; f12(); ids();
