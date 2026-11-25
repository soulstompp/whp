<?php
echo "before\n";
enum E: int
{
    const K = 2;
    case A = 1;
    case B = self::K;
}
echo "middle\n";
echo E::A->value, "\n";
echo "after\n";
