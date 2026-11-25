<?php
echo "before\n";
enum E
{
    case A;
    public static $x; // refused here
}
echo "after\n";
