<?php
// An abstract method is no callable, though its class has __callStatic.
abstract class A {
    abstract public static function am();
    public static function __callStatic($n, $a) {}
}
function take(callable $c) { return "ok"; }
echo "a\n";
echo take('A::am'), "\n";
