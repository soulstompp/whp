<?php
echo "before\n";
class A
{
    final static function m() {}
}
class B extends A
{
    static function m() {} // refused here
}
echo "after\n";
