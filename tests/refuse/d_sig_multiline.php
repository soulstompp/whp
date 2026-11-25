<?php
echo "before\n";
class A
{
    function m($a) {}
}
class B extends A
{
    public
    function // refused here
    m(
        $a,
        $b
    )
    {
    }
}
echo "after\n";
