<?php
echo "before\n";
enum E: float // refused here
{
    case A = 1.5;
}
echo "after\n";
