<?php
echo "before\n";
enum E
{
    case A;
    abstract function m(); // refused here
}
echo "after\n";
