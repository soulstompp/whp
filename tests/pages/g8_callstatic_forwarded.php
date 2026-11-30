<?php
// A static method missing from a class that __callStatic answers, called through self:: or
// parent::, passes on the class called; named, it does not.
class A {
    static function __callStatic($name, $args) { echo "A::__callStatic $name ", static::class, "\n"; }
    function __call($name, $args) { echo "A::__call $name ", static::class, "\n"; }
}
class B extends A {
    static function s() {
        parent::foo();
        self::bar();
        static::baz();
        A::named();
        B::named();
    }
    function i() {
        parent::foo();
        self::bar();
        A::named();
    }
}
class C extends B {}
B::s();
C::s();
(new C)->i();
B::direct();
