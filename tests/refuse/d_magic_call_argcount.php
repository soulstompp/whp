<?php
echo "before\n";
class C
{
    function __call($a) {} // refused here
}
echo "after\n";
