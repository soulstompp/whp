<?php
echo "before\n";
class A
{
    function &m() { static $x = 1; return $x; }
}
class B extends A
{
    function &m() { static $y = 2; return $y; }
}
echo "after\n";
