<?php
echo "before\n";
class A
{
    final const X = 1;
}
class B extends A // refused here
{
    const X = 2;
}
echo "after\n";
