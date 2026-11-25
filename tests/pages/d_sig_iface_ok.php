<?php
echo "before\n";
interface I
{
    function m($a);
}
class C implements I
{
    function m($a, $b = 0) {}
}
echo "after\n";
