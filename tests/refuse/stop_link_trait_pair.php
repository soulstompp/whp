<?php
echo "before\n";
trait A {
    function m($x) {}
}
trait B {
    abstract function m($x, $y);
}
class C {
    use A, B;
}
