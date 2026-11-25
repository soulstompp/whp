<?php
echo "before\n";
interface I
{
    function n();
}
class A
{
    final function m() {}
}
class B extends A implements I
{
    function n() {}
}
echo "after\n";
