<?php
echo "before\n";
abstract class A {
    abstract function __construct(int $x, string $more = "m");
}
class B extends A {
    function __construct(int $x, string $more = "m") {}
}
class C extends B {
    function __construct(int $x) {}
}
