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
interface K extends I, J // refused here
{
}
echo "after\n";
