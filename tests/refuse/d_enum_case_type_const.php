<?php
echo "before\n";
enum E: int
{
    const K = "x";
    case A = self::K;
}
echo "middle\n";
echo E::A->value, "\n"; // refused here
echo "after\n";
