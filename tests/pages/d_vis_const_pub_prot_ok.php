<?php
echo "before\n";
class A
{
    const X = 1;
}
class B extends A
{
    public const X = 2;
}
echo "after\n";
