<?php
echo "before\n";
class A
{
}
abstract class B extends A
{
    abstract function m();
}
echo "after\n";
