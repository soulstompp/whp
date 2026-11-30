<?php
class A {
    static function __callStatic($a, $b) {
        echo "callStatic $a\n";
    }
}
class B {}
class C {
    function __construct() {
        echo "C ctor\n";
    }
}
class D extends C {
    function t() {
        parent::__construct();
        A::__construct();
    }
}
class E {
    function __call($a, $b) {
        echo "call $a\n";
    }
    function t() {
        E::__CONSTRUCT();
    }
}
foreach ([fn() => B::__construct(), fn() => C::__construct(), fn() => (new D)->t(), fn() => (new E)->t()] as $f) {
    try {
        $f();
    } catch (Error $e) {
        echo get_class($e), ": ", $e->getMessage(), "\n";
    }
}
A::__construct();
