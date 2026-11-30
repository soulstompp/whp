<?php
echo "before\n";
enum E: int
{
    case A = 7;
}
echo "middle\n";
echo E::A->name, "\n";
echo "after\n";
