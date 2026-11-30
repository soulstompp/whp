<?php
echo "before\n";
class A
{
    protected static function m() {}
}
class B extends A
{
    public static function m() {}
}
echo "after\n";
