<?php
echo "before\n";
class C
{
    function __set($a) {} // refused here
}
echo "after\n";
