<?php
echo "before\n";
class B extends A // refused here
{
    protected $x;
}
class A
{
    public $x;
}
echo "after\n";
