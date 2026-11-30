<?php
// A destructor the running code may not reach is not called: PHP throws where the object's last
// holder goes, from the scope of the code then running, the object's own class named; a call's
// own variables go once the call has returned, in the code it returns to; and the object goes
// after the throwable is made. A protected destructor is reached along its line of
// declarations.
class B { private function __destruct() { echo __METHOD__, "\n"; } static function mk() { $x = new B; unset($x); echo "in B\n"; } }
class D extends B {}
class P { protected function __destruct() { echo __METHOD__, "\n"; } }
class Q extends P { static function mk() { $x = new P; unset($x); echo "in Q\n"; } }
B::mk();
Q::mk();
function shown(Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' (line ', $e->getLine(), ', ', count($e->getTrace()), " frames)\n"; }
function f() { $x = new D; echo "in f\n"; }
try { f(); } catch (Error $e) { shown($e); }
try { $p = new P; unset($p); } catch (Error $e) { shown($e); }
try { $p = new P; $p = null; echo "not here\n"; } catch (Error $e) { shown($e); }
try { $p = new P; $p = null; } catch (Error $e) { echo spl_object_id($e), "\n"; }
$a = new stdClass; var_dump(spl_object_id($a));
unset($e);
$b = new stdClass; var_dump(spl_object_id($b));
$c = new stdClass; var_dump(spl_object_id($c));
class K { function m() { $x = new P; } }
try { (new K)->m(); } catch (Error $e) { shown($e); }
class L { protected function __destruct() { echo __METHOD__, "\n"; } function m() { $x = new L; } }
try { $l = new L; $l->m(); } catch (Error $e) { shown($e); var_dump($e->getPrevious()); }
try { (new L)->m(); } catch (Error $e) { shown($e); $p = $e->getPrevious(); shown($p); var_dump($p->getPrevious()); }
try { unset($l); } catch (Error $e) { shown($e); }
class A { protected function __destruct() { echo __METHOD__, "\n"; } }
class AB extends A { static function k() { $c = new AC; $c = null; echo "k done\n"; } }
class AC extends A { protected function __destruct() { echo __METHOD__, "\n"; } }
AB::k();
class M { function __destruct() { throw new Exception("M"); } function m() { $x = new L; } }
try { (new M)->m(); } catch (Throwable $e) { shown($e); shown($e->getPrevious()); }
function g($a) { $x = new P; return 1; }
function h() { return g(2) + 1; }
try { h(); } catch (Error $e) { shown($e); echo $e->getTraceAsString(), "\n"; }
unset($e);
echo "done\n";
