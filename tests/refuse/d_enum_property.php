<?php
echo "before\n";
enum E
{
    case A;
    public $x; // refused here
}
echo "after\n";
