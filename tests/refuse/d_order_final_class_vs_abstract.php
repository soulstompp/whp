<?php
echo "before\n";
final class A
{
}
class B extends A
{
    abstract function m(); // refused here
}
echo "after\n";
