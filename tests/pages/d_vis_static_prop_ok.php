<?php
echo "before\n";
class A
{
    private static $x = 1;
}
class B extends A
{
    public static $x = 2;
}
echo "after\n";
