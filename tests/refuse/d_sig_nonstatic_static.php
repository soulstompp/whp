<?php
echo "before\n";
class A
{
    static function m() {}
}
class B extends A
{
    function m() {}
}
echo "after\n";
