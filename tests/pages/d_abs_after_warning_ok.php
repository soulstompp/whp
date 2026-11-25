<?php
echo "before\n";
class W
{
    private function p() {}
}
abstract class A { abstract function m(); }
class C extends A
{
    function m() {}
}
echo "after\n";
