<?php
echo "before\n";
class C implements IteratorAggregate
{
    function getIterator(): Iterator { return new ArrayIterator([]); }
}
echo "after\n";
