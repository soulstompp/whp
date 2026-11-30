<?php
echo "before\n";
class A
{
    protected $x = 1;
}
class B extends A // refused here
{
    private $x = 2;
}
echo "after\n";
