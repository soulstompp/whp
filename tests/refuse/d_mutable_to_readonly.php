<?php
echo "before\n";
class A
{
    public int $x;
}
class B extends A // refused here
{
    public readonly int $x;
}
echo "after\n";
