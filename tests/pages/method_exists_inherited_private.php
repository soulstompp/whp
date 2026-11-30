<?php
// `method_exists()` of a class named by a string has the private methods the class declares or
// takes from a trait, never those it inherits; of an object, every one.
trait T { private function tp() {} }
class A { private function ap() {} private static function aps() {} protected function aq() {} }
class B extends A { use T; private function bp() {} }
class C extends B { private function ap() {} }
class D extends B {}
foreach (['ap', 'aps', 'aq', 'bp', 'tp', 'none'] as $m) {
    echo $m, ': ';
    foreach ([method_exists('B', $m), method_exists('C', $m), method_exists('D', $m),
              method_exists('\D', $m), method_exists('d', $m), method_exists(new D, $m),
              method_exists(new C, $m)] as $r) {
        echo $r ? 'y' : 'n';
    }
    echo "\n";
}
