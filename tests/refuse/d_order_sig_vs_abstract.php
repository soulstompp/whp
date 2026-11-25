<?php
echo "before\n";
abstract class A
{
    abstract function m($a);
    abstract function n();
}
class B extends A
{
    function m($a, $b) {} // refused here
}
echo "after\n";
