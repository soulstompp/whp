<?php
echo "before\n";
class C implements Countable
{
    #[\ReturnTypeWillChange]
    function count() { return 0; }
}
echo count(new C), "\n";
echo "after\n";
