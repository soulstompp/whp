<?php
echo "before\n";
class A
{
    public static function m() {}
}
class B extends A
{
    protected static function m() {} // refused here
}
echo "after\n";
