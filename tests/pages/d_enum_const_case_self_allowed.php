<?php
echo "before\n";
enum E: int
{
    case A = 1;
    const C = self::A;
    const D = self::A->value;
}
echo E::C->name, E::D, "\n";
echo "after\n";
