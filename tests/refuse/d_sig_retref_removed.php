<?php
echo "before\n";
class A
{
    function &m() { static $x = 1; return $x; }
}
class B extends A
{
    function m() { return 2; } // refused here
}
echo "after\n";
