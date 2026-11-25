<?php
echo "before\n";
abstract class A
{
    abstract static function m();
}
class C extends A
{
    static function m() {}
}
echo "after\n";
