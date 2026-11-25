<?php
echo "before\n";
class C implements Countable
{
    function count() { return 0; } // refused here
}
echo count(new C), "\n";
echo "after\n";
