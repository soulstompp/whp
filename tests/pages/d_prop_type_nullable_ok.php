<?php
echo "before\n";
class A
{
    public ?int $x = 1;
}
class B extends A
{
    public ?int $x = null;
}
echo "after\n";
