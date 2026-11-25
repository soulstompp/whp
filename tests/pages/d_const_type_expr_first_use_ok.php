<?php
echo "before\n";
class A
{
    const int X = self::Y;
    const Y = 7;
}
echo "middle\n";
echo A::X, "\n";
echo "after\n";
