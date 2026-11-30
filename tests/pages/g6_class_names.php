<?php
// `new C::$name` takes its class from the static property; `self::{'class'}`, `static::` and
// `parent::` give the class's name, a class named as written does not; `__METHOD__` outside a
// method is empty; `constant()` and `defined()` read `self::`, `static::` and `parent::`.
class B
{
}
class A
{
    public static $prop = B::class;
    public static $className = 'stdClass';
}
var_dump(new A::$prop);
$test = 'A';
var_dump(new $test::$className);
$weird = [0 => (object) ['foo' => 'A']];
var_dump(new $weird[0]->foo::$className);
class P
{
    const PC = 'pc';
}
class Foo extends P
{
    const X = __METHOD__;
    const Y = __FUNCTION__;
    const Z = __CLASS__;
    public $p = __METHOD__;
    static $q = __FUNCTION__;
    static function t()
    {
        foreach (['class', 'CLASS', 'Class'] as $c) {
            var_dump(self::{$c}, static::{$c}, parent::{$c});
        }
        try {
            var_dump(Foo::{'class'});
        } catch (Error $e) {
            echo $e->getMessage(), "\n";
        }
        foreach (['self::X', 'static::X', 'parent::PC', 'STATIC::BY', 'Self::X'] as $n) {
            var_dump(defined($n), constant($n));
        }
        var_dump(defined('parent::PP'), defined('static::Q'));
    }
}
class Bar extends Foo
{
    const BY = 'by';
}
Bar::t();
var_dump(Foo::X, Foo::Y, Foo::Z, (new Foo)->p, Foo::$q);
enum E
{
    const C = __METHOD__;
    case A;
}
var_dump(E::C);
foreach (['self::X', 'static::X', 'parent::X'] as $n) {
    try {
        var_dump(defined($n));
    } catch (Error $e) {
        echo $e->getMessage(), "\n";
    }
    try {
        var_dump(constant($n));
    } catch (Error $e) {
        echo $e->getMessage(), "\n";
    }
}
class Q
{
    static function t()
    {
        try {
            var_dump(constant('parent::X'));
        } catch (Error $e) {
            echo $e->getMessage(), "\n";
        }
    }
}
Q::t();
