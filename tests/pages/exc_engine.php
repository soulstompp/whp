<?php
// (a declaration only exc_engine_later.php needs)
echo "1: "; try { $r = intdiv(1, 0); echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "2: "; try { $r = 1 % 0; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "3: "; try { $r = 1 / 0; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "4: "; try { $r = 1.5 / 0; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "5: "; try { $r = fmod(1, 0); echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "6: "; try { $r = intdiv(PHP_INT_MIN, -1); echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "7: "; try { $r = PHP_INT_MIN % -1; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "8: "; try { $r = 1 << -1; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "9: "; try { $r = 1 >> -1; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "10: "; try { $r = strlen(); echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
// 11: at 5b2
echo "12: "; try { $r = strlen([]); echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
// 13: in exc_engine_later.php
echo "14: "; try { $r = undefined_fn(); echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "15: "; try { $r = (new stdClass)->nomethod(); echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "16: "; try { $r = NoClass::m(); echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "17: "; try { $r = new NoClass; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "18: "; try { $r = str_repeat("x", -1); echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "19: "; try { $r = array_fill(0, -1, 0); echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
// 20: at 5b2
echo "21: "; try { $r = match(5) { 1 => 'a' }; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "22: "; try { $r = match("str") { 1 => 'a' }; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "23: "; try { $n = null; $n->m(); $r = null; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "24: "; try { $s = "str"; $s->m(); $r = null; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
// 25: in exc_engine_later.php
echo "26: "; try { $r = [] + 1; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "27: "; try { $r = "abc" * 2; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "28: "; try { $a = [1]; $a[[]] = 1; $r = null; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
// 29: in exc_engine_later.php
echo "30: "; try { abstract class AbsE { abstract function m(); } new AbsE; $r = null; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "31: "; try { interface IfE {} new IfE; $r = null; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
// 32: in exc_engine_later.php
// 33: in exc_engine_later.php
echo "34: "; try { class PrivE { private function p() {} } (new PrivE)->p(); $r = null; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "35: "; try { class PrivP { private $p = 1; } $r = (new PrivP)->p; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "36: "; try { class StatE { function m() {} } StatE::m(); $r = null; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
// 37: in exc_engine_later.php
echo "38: "; try { $r = PHP_INT_MAX + 1; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "39: "; try { $r = 2 ** -1; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
// 40: in exc_engine_later.php
// 41: in exc_engine_later.php
// 42: in exc_engine_later.php
echo "43: "; try { $r = new Exception([]); echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "44: "; try { class TwoArgs { function __construct($a, $b) {} } new TwoArgs(1); $r = null; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "45: "; try { class ProtC { protected function __construct() {} } new ProtC; $r = null; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
// 46: in exc_engine_later.php
echo "47: "; try { $o = new stdClass; $r = $o[0]; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
// 48: at 5b2
echo "49: "; try { $r = [new stdClass => 1]; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "50: "; try { throw new stdClass; $r = null; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "51: "; try { $r = intdiv(1.0, 0); echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "52: "; try { $r = 0 % 0; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "53: "; try { $r = -1 << 64; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "54: "; try { $r = 1 << 64; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
// 55: in exc_engine_later.php
// 56: in exc_engine_later.php
// 57: at 5b2
echo "58: "; try { $r = str_contains(); echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "59: "; try { $r = strlen(1, 2, 3); echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
// 60: in exc_engine_later.php
// 61: in exc_engine_later.php
echo "62: "; try { $r = NoClass::CONST; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "63: "; try { $r = stdClass::NOPE; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "64: "; try { $r = stdClass::$nope; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "65: "; try { abstract class AbsS { abstract static function m(); } AbsS::m(); $r = null; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "66: "; try { trait TrI {} new TrI; $r = null; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "67: "; try { enum EnI { case A; } new EnI; $r = null; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
// 68: in exc_engine_later.php
// 69: in exc_engine_later.php
echo "70: "; try { $r = [1, 2][5] ?? throw new OutOfRangeException("idx"); echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
