<?php
echo "before\n";
class A
{
    protected $x = 1;
}
class B extends A
{
    protected $x = 2;
}
echo "after\n";
