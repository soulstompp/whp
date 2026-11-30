<?php
echo "before\n";
trait T
{
    final function m() { return "t"; }
}
class A
{
    use T;
    function m() { return "a"; }
}
echo (new A)->m(), "\n";
echo "after\n";
