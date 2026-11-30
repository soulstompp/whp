<?php
echo "before\n";
class A
{
    function m($a = 1) {}
}
class B extends A
{
    function m($a = 2) {}
}
echo "after\n";
