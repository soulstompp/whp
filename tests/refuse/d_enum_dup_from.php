<?php
echo "before\n";
enum E: int
{
    case A = 1;
    case B = 1;
}
echo "middle\n";
var_dump(E::tryFrom(1)); // refused here
echo "after\n";
