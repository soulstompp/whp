<?php
echo "before\n";
abstract class A
{
    abstract function __construct($a);
}
class B extends A
{
    function __construct($a, $b) {} // refused here
}
echo "after\n";
