<?php
echo "before\n";
class A
{
    function m($a) {}
    function n() {}
}
class B extends A
{
    function n($x = 1) {}
    function m($a, $b = 1) {}
}
echo "after\n";
