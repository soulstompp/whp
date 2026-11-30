<?php
class Foo {
    public static $bar = array(
        FOO => "bar" // refused here
    );
    public static function m() {
        echo "m\n";
    }
}
Foo::m();
$foo = new Foo();
