<?php
echo "before\n";
class C
{
    function __get(&$a) {} // refused here
}
echo "after\n";
