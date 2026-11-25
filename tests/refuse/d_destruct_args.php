<?php
echo "before\n";
class C
{
    function __destruct($x) {} // refused here
}
echo "after\n";
