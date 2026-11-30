<?php
echo "before\n";
enum E
{
    case A;
    const A = 1; // refused here
}
echo "after\n";
