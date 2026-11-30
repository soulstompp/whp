<?php
echo "before\n";
class A
{
    const int X = 1;
}
class B extends A // refused here
{
    const string X = "a";
}
echo "after\n";
