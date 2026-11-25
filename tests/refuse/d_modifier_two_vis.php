<?php
echo "before\n";
class C
{
    public private $x; // refused here
}
echo "after\n";
