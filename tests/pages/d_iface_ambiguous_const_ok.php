<?php
echo "before\n";
interface I
{
    const X = 1;
}
interface J
{
    const Y = 2;
}
class C implements I, J
{
}
echo "after\n";
