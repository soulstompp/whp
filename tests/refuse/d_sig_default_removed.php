<?php
echo "before\n";
class A
{
    function m($a = 1) {}
}
class B extends A
{
    function m($a) {}
}
echo "after\n";
