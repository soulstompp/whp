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
interface K extends I, J
{
}
echo "after\n";
