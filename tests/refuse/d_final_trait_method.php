<?php
echo "before\n";
trait T
{
    final function m() {}
}
class A
{
    use T;
}
class B extends A
{
    function m() {} // refused here
}
echo "after\n";
