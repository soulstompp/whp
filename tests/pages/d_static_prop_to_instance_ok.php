<?php
echo "before\n";
class A
{
    public static $x = 1;
}
class B extends A
{
    public static $x = 2;
}
echo B::$x, A::$x, "\n";
echo "after\n";
