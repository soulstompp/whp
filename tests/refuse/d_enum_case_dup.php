<?php
echo "before\n";
enum E
{
    case A;
    case A; // refused here
}
echo "after\n";
