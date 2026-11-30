<?php
// Too few arguments to a page's own functions, methods and constructors.
function show($t) { echo get_class($t), ": ", $t->getMessage(), " @", $t->getLine(), "\n", $t->getTraceAsString(), "\n"; }
function two($a, $b) { return 1; }
function opt($a, $b, $c = 1) { return 1; }
function none() { return 1; }
class A { function m($x) {} static function s($x, $y) {} function __construct($p = 0, $q = null) {} }
class B { function __construct(
  $p,
  $q) {} }
try { two(1); } catch (Throwable $t) { show($t); }
try { two(); } catch (Throwable $t) { show($t); }
try { opt(1); } catch (Throwable $t) { show($t); }
try { (new A)->m(); } catch (Throwable $t) { show($t); }
try { A::s(1); } catch (Throwable $t) { show($t); }
try { new B(1); } catch (Throwable $t) { show($t); }
try { new B; } catch (Throwable $t) { show($t); }
var_dump(none(1, 2));
function inner($a, $b) { return 1; }
function outer() { return inner(1); }
try { outer(); } catch (Throwable $t) { show($t); }
class D { function __destruct() { echo "D gone\n"; } }
function hold($a, $b) { return 1; }
try { hold(new D); } catch (Throwable $t) { echo "caught\n"; show($t); }
echo "end\n";
