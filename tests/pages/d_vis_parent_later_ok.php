<?php
echo "before\n";
class B extends A
{
    public $x;
}
class A
{
    public $x;
}
echo "after\n";
