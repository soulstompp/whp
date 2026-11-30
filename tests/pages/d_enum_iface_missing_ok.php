<?php
echo "before\n";
interface I
{
    function m();
}
enum E implements I
{
    case A;
    function m() {}
}
echo "after\n";
