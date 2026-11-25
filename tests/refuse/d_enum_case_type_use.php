<?php
echo "before\n";
enum E: int
{
    case A = "x";
}
echo "middle\n";
echo E::A->value, "\n"; // refused here
echo "after\n";
