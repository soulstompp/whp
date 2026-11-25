<?php
echo "before\n";
class C implements Countable
{
    function count($x = 0): int { return 0; }
}
echo "after\n";
