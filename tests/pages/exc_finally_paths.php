<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function f1() { foreach ([new D('a1')] as $x) { try { return "r1"; } finally { echo "fin "; } } }
echo f1(), "\n";
function f2() { switch (1) { case 1: try { return new D('r2'); } finally { echo "fin2 "; } } }
$r = f2(); echo "got "; unset($r); echo "\n";
function f3() { foreach ([1, 2] as $i) { foreach ([3, 4] as $j) { try { if ($j == 4) continue 2; echo "$i$j "; } finally { echo "f$i$j "; } } } return "r3"; }
echo f3(), "\n";
function f4() { try { try { throw new Exception("a"); } finally { echo "in "; } } catch (Exception $e) { return "c" . $e->getMessage(); } finally { echo "out "; } }
echo f4(), "\n";
function f5() { try { return "x"; } finally { try { return "y"; } finally { echo "inner "; } } }
echo f5(), "\n";
function f6() { $i = 0; while (true) { try { try { if (++$i > 2) break; } finally { echo "a$i "; } } finally { echo "b$i "; } } return $i; }
echo f6(), "\n";
function f7() { try { throw new Exception("1"); } catch (Exception $e) { try { throw new Exception("2"); } finally { echo "f7 "; } } }
try { f7(); } catch (Exception $e) { echo $e->getMessage(), " ", $e->getPrevious() ? "p" : "np", "\n"; }
function f8() { try { $a = [new D('t1'), f8b()]; } catch (Exception $e) { echo "c8 "; } echo "e8\n"; }
function f8b() { throw new Exception("x"); }
f8();
function f9($x) { try { echo "t "; throw new Exception("q"); } finally { echo "f "; } }
try { f9(new D('arg9')); } catch (Exception $e) { echo "caught9\n"; }
try { $s = "pre" . f8b(); } catch (Exception $e) { echo "c10\n"; }
function f11() { static $n = 0; try { if ($n++ < 2) return f11(); throw new Exception("deep"); } finally { echo "u$n "; } }
try { f11(); } catch (Exception $e) { echo "c11\n"; }
$k = [1, 2, 3];
try { foreach ($k as $x) { foreach ($k as $y) { if ($y == 2) throw new Exception("n"); } } } catch (Exception $e) { echo "c12 $x$y\n"; }
function f13() { try { return 1; } finally { throw new Exception("over-return"); } }
try { f13(); } catch (Exception $e) { echo "c13 ", $e->getMessage(), "\n"; }
function f14() { for ($i = 0; $i < 3; $i++) { try { continue; } finally { echo "c$i "; } } return "f14"; }
echo f14(), "\n";
echo "end\n";
