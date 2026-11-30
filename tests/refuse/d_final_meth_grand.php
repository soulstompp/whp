<?php
echo "before\n";
class A
{
    final function m() {}
}
class B extends A {}
class C extends B
{
    function m() {} // refused here
}
echo "after\n";
