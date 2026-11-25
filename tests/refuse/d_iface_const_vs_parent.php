<?php
echo "before\n";
interface I
{
    const X = 1;
}
class P
{
    const X = 2;
}
class C extends P implements I // refused here
{
}
echo C::X, "\n";
echo "after\n";
