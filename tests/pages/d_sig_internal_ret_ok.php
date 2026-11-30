<?php
echo "before\n";
class C implements Countable
{
    function count(): int { return 0; }
}
echo count(new C), "\n";
echo "after\n";
