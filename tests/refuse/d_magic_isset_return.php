<?php
echo "before\n";
class C
{
    function __isset($n): int { return 1; } // refused here
}
echo "after\n";
