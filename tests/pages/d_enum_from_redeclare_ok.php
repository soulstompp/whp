<?php
echo "before\n";
enum E: int
{
    case A = 1;
}
echo E::from(1)->name, "\n";
echo "after\n";
