<?php
echo "before\n";
abstract class A
{
    abstract function m();
    abstract function n();
}
class C extends A // refused here
{
}
echo "after\n";
