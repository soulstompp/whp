<?php
echo "before\n";
class A
{
    public int $x = 1;
}
class B extends A // refused here
{
    public ?int $x = null;
}
echo "after\n";
