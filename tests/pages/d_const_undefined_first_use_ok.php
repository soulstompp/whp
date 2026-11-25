<?php
echo "before\n";
class A
{
    const X = B::Y;
}
class B
{
    const Y = 3;
}
echo "middle\n";
echo A::X, "\n";
echo "after\n";
