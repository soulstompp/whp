<?php
echo "before\n";
interface I
{
    const X = 1;
}
interface J
{
    const X = 2;
}
class C implements I, J // refused here
{
}
echo "after\n";
