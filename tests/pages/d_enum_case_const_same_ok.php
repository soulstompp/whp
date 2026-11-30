<?php
echo "before\n";
enum E
{
    case A;
    const B = 1;
}
echo E::B, "\n";
echo "after\n";
