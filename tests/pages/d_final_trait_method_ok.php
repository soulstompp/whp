<?php
echo "before\n";
trait T
{
    function m() {}
}
class A
{
    use T;
}
class B extends A
{
    function m() {}
}
echo "after\n";
