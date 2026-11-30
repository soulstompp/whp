<?php
echo "before\n";
class A
{
    final function m() {}
}
class B extends A {}
class C extends B
{
    function m() {}
}
echo "after\n";
