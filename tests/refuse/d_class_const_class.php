<?php
echo "before\n";
class C
{
    const class = 1; // refused here
}
echo "after\n";
