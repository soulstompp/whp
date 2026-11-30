<?php
// PHP warns of a magic method that is not public, and of a private final one, as it compiles the
// class; the magic method runs all the same.
namespace N;
class C {
    private function __get($n) { return "got $n"; }
    protected function __call($n, $a) { return "call $n"; }
    private static function __callStatic($n, $a) { return "static $n"; }
    private function __isset($n) { return true; }
    protected function __set($n, $v) { echo "set $n\n"; }
    private function __unset($n) { echo "unset $n\n"; }
    private function __clone() {}
    final private function __construct() {}
    public static function make() { return new C; }
    final private function fp() {}
}
trait T { private function __Get($n) { return "trait $n"; } final private function tp() {} }
class D { use T; }
$c = C::make();
echo $c->x, "\n", $c->m(), "\n", C::s(), "\n", isset($c->y) ? "set" : "unset", "\n";
$c->z = 1;
unset($c->w);
echo (new D)->q, "\n";
