<?php
echo "before\n";
class A
{
    public static $x = 1;
}
class B extends A // refused here
{
    private static $x = 2;
}
echo "after\n";
