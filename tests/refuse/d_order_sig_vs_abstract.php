<?php
echo "before\n";
abstract class A
{
    abstract function m($a);
    abstract function n();
}
class B extends A
{
    function m($a, $b) {}
}
echo "after\n";
