<?php
echo "before\n";
class A
{
    const int X = "a"; // refused here
}
echo "after\n";
