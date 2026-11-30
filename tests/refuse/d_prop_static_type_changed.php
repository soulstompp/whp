<?php
echo "before\n";
class A
{
    public static int $x = 1;
}
class B extends A // refused here
{
    public static string $x = "s";
}
echo "after\n";
