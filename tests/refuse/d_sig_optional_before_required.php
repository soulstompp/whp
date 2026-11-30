<?php
echo "before\n";
class A
{
    function m($a = 1, $b) {} // refused here
}
echo "after\n";
