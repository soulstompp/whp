<?php
class Foo {
    public int $bar;
    public function __get($name) {
        return "5";
    }
}
$foo = new Foo;
try {
    var_dump($foo->bar);
} catch (Error $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
unset($foo->bar);
var_dump($foo->bar);
