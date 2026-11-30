<?php
echo "before\n";
interface I
{
    const X = 1;
}
class P
{
    const Y = 2;
}
class C extends P implements I
{
}
echo C::X, "\n";
echo "after\n";
