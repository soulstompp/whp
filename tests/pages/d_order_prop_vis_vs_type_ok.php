<?php
echo "before\n";
class A
{
    public int $x;
}
class B extends A
{
    public int $x;
}
echo "after\n";
