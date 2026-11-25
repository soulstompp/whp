<?php
echo "before\n";
enum E // refused here
{
    case A;
    function __construct() {}
}
echo "after\n";
