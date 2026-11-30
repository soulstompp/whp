<?php
echo "before\n";
class A
{
    const X = 1;
}
class B extends A
{
    const X = 2;
}
echo B::X, "\n";
echo "after\n";
