<?php
// A class's missing method called by a value naming the class, from inside an object of it: a
// call of a value passes no object, so the method __call answers is one not static.
class Foo {
    function t($m) {
        try {
            $m();
        } catch (Error $e) {
            echo get_class($e), ": ", $e->getMessage(), "\n";
        }
    }
    function __call($name, $args) { echo "__call $name\n"; }
}
class Sub extends Foo {}
class Both {
    function t($m) {
        try {
            $m();
        } catch (Error $e) {
            echo get_class($e), ": ", $e->getMessage(), "\n";
        }
    }
    function __call($name, $args) { echo "__call $name\n"; }
    static function __callStatic($name, $args) { echo "__callStatic $name\n"; }
}
$x = new Foo;
$x->t(['Foo', 'bar']);
$x->t('Foo::bar');
$x->t(['foo', 'BaR']);
(new Sub)->t(['Foo', 'bar']);
$x->t(['Sub', 'bar']);
(new Both)->t(['Both', 'bar']);
(new Both)->t('Both::bar');
$m = ['Both', 'bar'];
$m();
try {
    $m = ['Foo', 'bar'];
    $m();
} catch (Error $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
call_user_func([$x, 't'], ['Foo', 'bar']);
