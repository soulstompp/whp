<?php
echo "before\n";
class C
{
    static const X = 1; // refused here
}
echo "after\n";
