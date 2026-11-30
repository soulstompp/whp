<?php
echo "before\n";
class A
{
    protected const X = 1;
}
class B extends A
{
    protected const X = 2;
}
echo "after\n";
