<?php
echo "before\n";
class A
{
    public static int $x = 1;
}
class B extends A
{
    public static int $x = 2;
}
echo "after\n";
