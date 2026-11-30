<?php
echo "before\n";
class A
{
    const X = 1;
    const X = 2; // refused here
}
echo "after\n";
