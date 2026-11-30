<?php
echo "before\n";
class A
{
    const X = self::Y;
    const Y = 1;
}
echo "middle\n";
echo A::X, "\n";
echo "after\n";
