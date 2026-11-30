<?php
echo "before\n";
abstract class C
{
    abstract public $x; // refused here
}
echo "after\n";
