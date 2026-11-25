<?php
echo "before\n";
class A
{
    function m($a) {}
}
class B extends A
{
    function m($a, $b = 2) {}
}
echo "after\n";
