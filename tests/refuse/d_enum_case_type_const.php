<?php
echo "before\n";
enum E: int
{
    const K = "x";
    case A = self::K;
}
echo "middle\n";
echo E::A->value, "\n";
echo "after\n";
