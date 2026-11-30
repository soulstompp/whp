<?php
echo "before\n";
class A
{
    static function m() {}
}
class B extends A
{
    function m() {} // refused here
}
echo "after\n";
