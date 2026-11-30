<?php
class Foo {
    public int $bar;
    public $plain;
    public function __get($name) {
        return "violate";
    }
}
$foo = new Foo;
unset($foo->plain);
var_dump($foo->plain);
$foo->bar = "1";
unset($foo->bar);
var_dump($foo->bar);
