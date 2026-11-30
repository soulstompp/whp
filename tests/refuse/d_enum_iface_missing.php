<?php
echo "before\n";
interface I
{
    function m();
}
enum E implements I
{
    case A;
}
echo "after\n";
