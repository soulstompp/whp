<?php
echo "before\n";
interface I
{
    private const X = 1; // refused here
}
echo "after\n";
