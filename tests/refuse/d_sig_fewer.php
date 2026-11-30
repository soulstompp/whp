<?php
echo "before\n";
class A
{
    function m($a, $b) { return "a"; }
}
class B extends A
{
    function m($a) { return "b"; } // refused here
}
echo (new B)->m(1, 2), "\n";
echo "after\n";
