<?php
echo "before\n";
interface I
{
    const X = 1;
}
class C implements I
{
    const X = 2;
}
echo C::X, "\n";
echo "after\n";
