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
interface J extends I
{
    const X = 3;
}
echo C::X, J::X, I::X, "\n";
echo "after\n";
