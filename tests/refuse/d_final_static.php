<?php
echo "before\n";
class A
{
    final static function m() {}
}
class B extends A
{
    static function m() {}
}
echo "after\n";
