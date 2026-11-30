<?php
echo "before\n";
trait T {
    abstract function m();
}
class C {
    use T;
    static function m() {}
}
echo "after\n";
