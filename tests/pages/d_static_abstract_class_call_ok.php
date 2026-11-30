<?php
echo "before\n";
abstract class A
{
    abstract static function m();
    static function call() { return static::m(); }
}
class B extends A
{
    static function m() { return "b"; }
}
echo B::call(), "\n";
echo "after\n";
