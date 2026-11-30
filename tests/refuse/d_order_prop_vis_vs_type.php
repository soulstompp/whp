<?php
echo "before\n";
class A
{
    public int $x;
}
class B extends A // refused here
{
    protected string $x;
}
echo "after\n";
