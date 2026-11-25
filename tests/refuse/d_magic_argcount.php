<?php
echo "before\n";
class C
{
    function __get($a, $b) {} // refused here
}
echo "after\n";
