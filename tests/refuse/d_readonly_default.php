<?php
echo "before\n";
class A
{
    public readonly int $x = 1; // refused here
}
echo "after\n";
