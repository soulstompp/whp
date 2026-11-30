<?php
echo "before\n";
class A
{
    final function m() {}
}
class B extends A {}
class C extends B
{
    function n() {}
}
echo "after\n";
