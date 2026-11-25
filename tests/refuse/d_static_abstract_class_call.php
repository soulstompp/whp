<?php
echo "before\n";
abstract class A
{
    abstract static function m();
    static function call() { return static::m(); } // refused here
}
echo A::call(), "\n";
echo "after\n";
