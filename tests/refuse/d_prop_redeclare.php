<?php
echo "before\n";
class A
{
    public $x = 1;
    public $x = 2; // refused here
}
echo "after\n";
