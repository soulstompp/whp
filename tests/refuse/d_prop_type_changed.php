<?php
echo "before\n";
class A
{
    public int $x = 1;
}
class B extends A // refused here
{
    public string $x = "2";
}
echo "after\n";
