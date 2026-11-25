<?php
echo "before\n";
class A
{
    final private const X = 1; // refused here
}
echo "after\n";
