<?php
echo "before\n";
abstract class A
{
    abstract function m();
}
abstract class B extends A
{
    abstract function n();
}
class C extends B // refused here
{
    function n() {}
}
echo "after\n";
