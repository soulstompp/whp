<?php
echo "before\n";
interface I
{
    final const X = 1;
}
class C implements I // refused here
{
    const X = 2;
}
echo "after\n";
