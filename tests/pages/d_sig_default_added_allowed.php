<?php
echo "before\n";
class A
{
    function m($a) {}
}
class B extends A
{
    function m($a = 5, $b = null) {}
}
echo "after\n";
