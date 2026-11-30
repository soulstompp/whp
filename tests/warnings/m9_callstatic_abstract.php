<?php
abstract class Foo {
    abstract public static function __callStatic($m, $a);
    abstract public function __call($m, $a);
}
class Bar extends Foo {
    public static function __callStatic($m, $a) {
        echo "callStatic $m\n";
    }
    public function __call($m, $a) {
        echo "call $m\n";
    }
    function t() {
        Foo::zap();
        static::zip();
    }
}
interface I {
    public static function __callStatic($m, $a);
}
Bar::x();
(new Bar)->t();
foreach (['Foo', 'I'] as $c) {
    try {
        $c::BAR();
    } catch (Error $e) {
        echo get_class($e), ": ", $e->getMessage(), "\n";
    }
}
Foo::bar();
