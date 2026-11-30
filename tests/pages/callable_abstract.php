<?php
// A callable naming an abstract method, or an interface's, is none.
abstract class A { abstract public static function am(); abstract public function ai(); public function check(callable $c) { return "ok"; } }
interface I { public static function im(); }
class B extends A { public static function am() {} public function ai() {} }
function take(callable $c) { return "ok"; }
foreach (['A::am', ['A', 'am'], 'A::ai', 'I::im', 'B::am'] as $c) {
    try { $r = take($c); } catch (TypeError $e) { $r = $e->getMessage(); }
    echo "take: $r\n";
    try { $r = (new B)->check($c); } catch (TypeError $e) { $r = $e->getMessage(); }
    echo "check: $r\n";
}
