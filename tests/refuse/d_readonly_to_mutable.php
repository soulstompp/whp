<?php
echo "before\n";
class A
{
    public readonly int $x;
}
class B extends A // refused here
{
    public int $x;
}
echo "after\n";
