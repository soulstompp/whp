<?php
echo "before\n";
enum E: int
{
    case A = 7;
}
echo "middle\n";
echo E::A->value, "\n";
echo "after\n";
