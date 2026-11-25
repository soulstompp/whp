<?php
echo "before\n";
readonly class A
{
    public $x; // refused here
}
echo "after\n";
