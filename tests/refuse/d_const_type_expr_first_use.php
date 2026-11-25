<?php
echo "before\n";
class A
{
    const int X = self::Y;
    const Y = "a";
}
echo "middle\n";
echo A::X, "\n"; // refused here
echo "after\n";
