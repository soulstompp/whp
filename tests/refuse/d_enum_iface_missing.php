<?php
echo "before\n";
interface I
{
    function m();
}
enum E implements I // refused here
{
    case A;
}
echo "after\n";
