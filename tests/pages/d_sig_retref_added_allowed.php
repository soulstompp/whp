<?php
echo "before\n";
class A
{
    function m() { return 1; }
}
class B extends A
{
    function &m() { static $y = 2; return $y; }
}
echo "after\n";
