<?php
echo "before\n";
enum E: int
{
    case A; // refused here
}
echo "after\n";
