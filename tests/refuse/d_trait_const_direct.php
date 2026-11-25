<?php
echo "before\n";
trait T
{
    const X = 1;
}
echo T::X, "\n"; // refused here
echo "after\n";
