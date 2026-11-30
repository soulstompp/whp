<?php
echo "before\n";
class A
{
    function m($a) {}
}
class B extends A
{
    public
    function
    m(
        $a,
        $b
    )
    {
    }
}
echo "after\n";
