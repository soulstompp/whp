<?php
echo "before\n";
class A
{
    function m($a) {}
    function n() {}
}
class B extends A
{
    function n($x) {}
    function m($a, $b) {} // refused here
}
echo "after\n";
