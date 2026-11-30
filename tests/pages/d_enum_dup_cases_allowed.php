<?php
echo "before\n";
enum E: int
{
    case A = 1;
    case B = 1;
}
echo "middle\n";
echo count(E::cases()), "\n";
echo "after\n";
