<?php
echo "before\n";
class A
{
    function m($a, $b = 1) { return "a"; }
}
class B extends A
{
    function m($x, $y = 2) { return "b"; }
}
echo (new B)->m(1), "\n";
echo "after\n";
