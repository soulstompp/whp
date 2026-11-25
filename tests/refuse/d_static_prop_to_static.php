<?php
echo "before\n";
class A
{
    public $x = 1;
}
class B extends A // refused here
{
    public static $x = 2;
}
echo "after\n";
