<?php
echo "before\n";
class A
{
    const int X = 1;
}
class B extends A
{
    const int X = 2;
}
echo "after\n";
