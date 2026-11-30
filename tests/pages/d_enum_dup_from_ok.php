<?php
echo "before\n";
enum E: int
{
    case A = 1;
    case B = 2;
}
echo "middle\n";
var_dump(E::tryFrom(1));
echo "after\n";
