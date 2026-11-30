<?php
echo "before\n";
abstract class A
{
    abstract static function m();
}
class C extends A
{
}
echo "after\n";
