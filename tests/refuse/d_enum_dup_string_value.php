<?php
echo "before\n";
enum E: string
{
    case A = "x";
    case B = "x";
}
echo "middle\n";
echo E::B->value, "\n"; // refused here
echo "after\n";
