<?php
// An expression passed where a parameter takes a variable by reference.
function show($t) { echo get_class($t), ": ", $t->getMessage(), " @", $t->getLine(), "\n", $t->getTraceAsString(), "\n"; }
function f(&$x) { echo "in f\n"; }
function g($a, &$x) { echo "in g\n"; }
function e($s) { echo "eval $s\n"; return $s; }
function r() { return [1]; }
class C { const K = [1]; public static $s = [1]; public $p = [1]; function m() { return [1]; }
  function t() { try { f($this); } catch (Throwable $t) { show($t); } } }
$a = [1, 2];
try { f(1); } catch (Throwable $t) { show($t); }
try { f($y = 3); } catch (Throwable $t) { show($t); } var_dump($y);
try { f($a ?: []); } catch (Throwable $t) { show($t); }
try { f([1, 2]); } catch (Throwable $t) { show($t); }
try { f($a + [3]); } catch (Throwable $t) { show($t); }
try { f((array)$a); } catch (Throwable $t) { show($t); }
try { f(C::K); } catch (Throwable $t) { show($t); }
try { f(PHP_EOL); } catch (Throwable $t) { show($t); }
try { g(e("first"), 2, e("third")); } catch (Throwable $t) { show($t); }
try { sort([3, 1]); } catch (Throwable $t) { show($t); }
try { settype("x", "int"); } catch (Throwable $t) { show($t); }
try { end($a ?: []); } catch (Throwable $t) { show($t); }
try { array_push([1], e("pushed")); } catch (Throwable $t) { show($t); }
try { later(1); } catch (Throwable $t) { show($t); }
function later(&$z) {}
try { f("s" . "t"); } catch (Throwable $t) { show($t); }
try { f(-1); } catch (Throwable $t) { show($t); }
try { f(null); } catch (Throwable $t) { show($t); }
try { f(__LINE__); } catch (Throwable $t) { show($t); }
try { f(true ? $a : $a); } catch (Throwable $t) { show($t); }
try { f(($a)); echo "ok paren\n"; } catch (Throwable $t) { show($t); }
try { f(isset($a)); } catch (Throwable $t) { show($t); }
try { f($a[0] ?? 1); } catch (Throwable $t) { show($t); }
$i = 1; $o = new C; $s = "x"; $n = null;
try { f($i++); } catch (Throwable $t) { show($t); } var_dump($i);
try { f(++$i); } catch (Throwable $t) { show($t); } var_dump($i);
try { f(empty($a)); } catch (Throwable $t) { show($t); }
try { f($a instanceof C); } catch (Throwable $t) { show($t); }
try { f(__CLASS__); } catch (Throwable $t) { show($t); }
try { f((object)$a); } catch (Throwable $t) { show($t); }
try { f(print "printed "); } catch (Throwable $t) { show($t); }
try { f(match(1) { 1 => 2 }); } catch (Throwable $t) { show($t); }
try { f(clone $o); } catch (Throwable $t) { show($t); }
try { f($s .= "y"); } catch (Throwable $t) { show($t); } var_dump($s);
try { f($n ??= 1); } catch (Throwable $t) { show($t); } var_dump($n);
try { f(!$a); } catch (Throwable $t) { show($t); }
try { f(~1); } catch (Throwable $t) { show($t); }
try { f("a$s"); } catch (Throwable $t) { show($t); }
try { f(C::class); } catch (Throwable $t) { show($t); }
try { f(-$i); } catch (Throwable $t) { show($t); }
try { f(1.5); } catch (Throwable $t) { show($t); }
try { g(1, 2); } catch (Throwable $t) { show($t); }
try { reset([1]); } catch (Throwable $t) { show($t); }
try { array_pop([1]); } catch (Throwable $t) { show($t); }
try { ksort($a + []); } catch (Throwable $t) { show($t); }
echo "end\n";
