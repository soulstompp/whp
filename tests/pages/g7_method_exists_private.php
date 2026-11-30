<?php
// method_exists by a class's name finds no private method another class declares; by an object
// it finds every one.
class A { private function p() {} private static function ps() {} protected function q() {} }
class B extends A {}
trait T { private function tp() {} }
class D extends A { use T; }
class E extends D {}
abstract class F { private function __construct() {} }
class G extends F {}
foreach ([['B', 'p'], ['B', 'ps'], ['B', 'q'], ['D', 'tp'], ['E', 'tp'], ['G', '__construct'],
          ['A', 'p'], ['E', 'P']] as [$c, $m]) {
    echo "$c::$m ";
    var_dump(method_exists($c, $m));
}
foreach ([['B', 'p'], ['B', 'ps'], ['E', 'tp'], ['E', 'nope']] as [$c, $m]) {
    echo "new $c, $m ";
    var_dump(method_exists(new $c, $m));
}
