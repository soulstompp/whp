<?php
echo "before\n";
enum E: int
{
    const K = 5;
    case A = self::K;
}
echo "middle\n";
echo E::A->value, "\n";
echo "after\n";
