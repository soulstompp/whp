<?php
echo "before\n";
class A
{
    public $x = 1;
}
class B extends A // refused here
{
    protected $x = 2;
}
echo "after\n";
