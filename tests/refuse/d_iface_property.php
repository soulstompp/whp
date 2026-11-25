<?php
echo "before\n";
interface I
{
    public $x; // refused here
}
echo "after\n";
