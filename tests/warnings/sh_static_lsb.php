<?php
// static:: in methods called as shutdown functions, and in a constructor and a destructor.
class Foo {
    protected static $className = 'Foo';
    public static function bar() {
        echo static::$className . "::bar\n";
    }
    public function __construct() {
        echo static::$className . "::__construct\n";
    }
    public function __destruct() {
        echo static::$className . "::__destruct\n";
    }
}
class FooChild extends Foo {
    protected static $className = 'FooChild';
}
register_shutdown_function(array('Foo', 'bar'));
register_shutdown_function(array('FooChild', 'bar'));
register_shutdown_function('FooChild::bar');
$foo = new Foo();
$fooChild = new FooChild();
unset($foo);
unset($fooChild);
echo "end\n";
