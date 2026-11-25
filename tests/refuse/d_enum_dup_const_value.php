<?php
echo "before\n";
enum E: int
{
    const K = 1;
    case A = 1;
    case B = self::K;
}
echo "middle\n";
echo E::A->value, "\n"; // refused here
echo "after\n";
