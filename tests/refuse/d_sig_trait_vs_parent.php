<?php
echo "before\n";
trait T
{
    function m($a, $b) {} // refused here
}
class P
{
    function m($a) {}
}
class C extends P
{
    use T;
}
echo "after\n";
