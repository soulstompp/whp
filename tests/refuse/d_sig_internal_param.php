<?php
echo "before\n";
class C implements Countable
{
    function count($x): int { return 0; } // refused here
}
echo "after\n";
