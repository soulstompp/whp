<?php
// A constructor the running code may not reach: `new` throws, and the object made for it is
// never destroyed as a live one, its id freed. A protected constructor begins a line of its own
// unless it implements an abstract one. By `::`, a private one with an object running is
// refused as private, and otherwise called statically; by `->`, it is a method.
class PrivateUser {
    private function __construct() {}
    public function __destruct() { echo "PrivateUser destroyed\n"; }
}
class Prot {
    protected function __construct() { echo __METHOD__, "\n"; }
    public function __destruct() { echo __METHOD__, "\n"; }
    static function make() { return new static; }
}
class Sub extends Prot {
    static function mk() { return new Prot; }
}
function caught($f) {
    try { $f(); } catch (Error $e) { echo get_class($e), ': ', $e->getMessage(), ' (line ', $e->getLine(), ")\n"; }
}
caught(function () { new PrivateUser(); });
caught(function () { $x = new PrivateUser; });
function f() { return new Prot; }
caught('f');
$p = Prot::make(); unset($p);
$s = Sub::mk(); unset($s);
class O { function g() { return new PrivateUser; } }
caught(function () { (new O)->g(); });

$a = new stdClass;
try { new PrivateUser; } catch (Error $e) { echo $e->getMessage(), "\n"; }
$b = new stdClass;
var_dump(spl_object_id($b));
unset($e);
$c = new stdClass;
var_dump(spl_object_id($c));

class A4 { protected function __construct() { echo __METHOD__, "\n"; } }
class B4 extends A4 {
    static function a() { return new C4; }
    static function b() { return new D4; }
}
class C4 extends A4 { protected function __construct() { echo __METHOD__, "\n"; } }
class D4 extends A4 { }
abstract class E { abstract protected function __construct(); }
class F4 extends E { protected function __construct() { echo __METHOD__, "\n"; } }
abstract class G extends E { static function g() { return new F4; } }
caught(fn() => B4::a());
caught(fn() => B4::b());
caught(fn() => G::g());
class H extends C4 { static function h() { return new C4; } }
caught(fn() => H::h());
class J extends A4 { static function j() { return new C4; } function __construct() {} }
caught(fn() => J::j());

class TP { private function __construct() { echo __METHOD__, "\n"; } private function f() {} static function mk() { return new TP; } }
class DP extends TP {
    function __construct() { echo __METHOD__, "\n"; }
    function a() { parent::__construct(); }
    function b() { TP::__construct(); }
    function c() { parent::f(); }
    static function d() { parent::__construct(); }
}
$d = new DP;
caught([$d, 'a']);
caught([$d, 'b']);
caught([$d, 'c']);
caught(['DP', 'd']);
class X { function g() { TP::__construct(); } }
caught([new X, 'g']);
class PP { protected function __construct() { echo __METHOD__, "\n"; } static function mk() { return new static; } }
class Q { function g() { PP::__construct(); } static function s() { PP::__construct(); } }
caught([new Q, 'g']);
caught(['Q', 's']);
caught(fn() => PP::__construct());
class R extends PP { function __construct() { parent::__construct(); } }
new R;
$t = TP::mk(); $pp = PP::mk();
caught(fn() => $t->__construct());
caught(fn() => $pp->__construct());
caught(fn() => $pp->__CONSTRUCT());
echo "done\n";
