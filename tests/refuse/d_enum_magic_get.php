<?php
echo "before\n";
enum E // refused here
{
    case A;
    function __get($n) {}
}
echo "after\n";
