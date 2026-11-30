<?php
echo "before\n";
class A
{
    public readonly int $x;
}
class B extends A
{
    public readonly int $x;
}
echo "after\n";
