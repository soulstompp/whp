<?php
echo "before\n";
class P {
    function m() {}
}
trait T {
    abstract function m(array $a);
}
class C extends P {
    use T;
}
