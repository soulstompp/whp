<?php
enum Suit { case A; }
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
echo "1: "; function a1() { $d = new D(1); throw new Exception("x"); } try { a1(); } catch (Exception $e) { echo "caught\n"; }
echo "2: "; function a2() { $d = new D(2); b2(); echo "never"; } function b2() { $e = new D('2b'); throw new Exception("y"); } try { a2(); } catch (Exception $e) { echo "caught\n"; }
echo "3: "; try { $t = new D(3); throw new Exception("z"); } catch (Exception $e) { echo "caught "; } echo "after "; unset($t); echo "\n";
echo "4: "; class DT { function __destruct() { throw new Exception("dtor-ex"); } } function a4() { $x = new DT; } try { a4(); } catch (Exception $e) { echo "caught ", $e->getMessage(), "\n"; }
echo "5: "; class DT2 { function __destruct() { try { throw new Exception("in"); } catch (Exception $e) { echo "inner-caught "; } } } function a5() { $x = new DT2; throw new Exception("out"); } try { a5(); } catch (Exception $e) { echo "outer ", $e->getMessage(), "\n"; }
echo "6: "; function a6() { $x = new DT; throw new Exception("orig"); } try { a6(); } catch (Exception $e) { echo $e->getMessage(), " prev=", $e->getPrevious()?->getMessage() ?? 'none', "\n"; }
echo "7: "; function rec($n) { if ($n == 0) throw new Exception("bottom"); rec($n - 1); } try { rec(3); } catch (Exception $e) { echo count($e->getTrace()), "\n", $e->getTraceAsString(), "\n"; }
echo "8: "; class M { function m($a) { throw new Exception("meth"); } static function s() { (new M)->m([1, 2]); } } try { M::s(); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
// 9: in exc_cross_later.php
echo "10: "; function args($s, $i, $f, $b, $n, $a, $o, $short, $neg, $ff) { throw new Exception("args"); } try { args("a long string beyond fifteen chars", 1, 1.5, true, null, [1], new stdClass, "short", -2, 1.0); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
// 11: in exc_cross_later.php
echo "12: "; class Ctor { function __construct() { throw new Exception("ctor"); } function __destruct() { echo "dtor-ran "; } } try { $c = new Ctor; } catch (Exception $e) { echo "caught ", isset($c) ? "set" : "unset", "\n"; }
echo "13: "; function throw_it() { throw new Exception(); } try { $o = new D(13); $o = throw_it(); } catch (Exception $e) { echo "caught "; } echo isset($o) ? "kept " : "gone ", "\n"; unset($o);
echo "14: "; function deep3() { throw new RuntimeException("d3"); } function deep2() { try { deep3(); } finally { echo "fin2 "; } } function deep1() { try { deep2(); } catch (LogicException $e) { echo "wrong "; } } try { deep1(); } catch (RuntimeException $e) { echo "top ", $e->getMessage(), "\n"; }
echo "15: "; class St { static function go() { throw new Exception("st"); } } try { St::go(); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
// 16: in exc_cross_later.php
echo "17: "; try { new Ctor; } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
// 18: in exc_cross_later.php
echo "19: "; class Mag { function __call($n, $a) { throw new Exception("magic"); } } try { (new Mag)->ghost(1); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
// 20: in exc_cross_later.php
echo "21: "; class Ts { function __toString(): string { throw new Exception("tostring"); } } try { echo "pre ", new Ts, " post"; } catch (Exception $e) { echo "| caught ", $e->getMessage(), "\n"; }
echo "22: "; function refarg(&$r) { $r = 2; throw new Exception("after write"); } $val = 1; try { refarg($val); } catch (Exception $e) { echo $val, "\n"; }
echo "23: "; $arr = [1, 2, 3]; try { foreach ($arr as $v) { if ($v == 2) throw new Exception("in loop"); echo $v; } } catch (Exception $e) { echo " ", $e->getMessage(), " v=", $v, "\n"; }
echo "24: "; function strargs($s) { throw new Exception("s"); } try { strargs("exactly15chars!"); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; } try { strargs("sixteen chars!!!"); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
echo "25: "; try { strargs("multi\nline"); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
echo "26: "; try { strargs(PHP_INT_MAX); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; } try { strargs(0.1); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; } try { strargs(Suit::A); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
echo "end\n";
