<?php
echo "before\n";
interface I
{
    function m($a);
}
class C implements I
{
    function m($a, $b) {} // refused here
}
echo "after\n";
