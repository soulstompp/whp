<?php
echo "before\n";
class A
{
    function m() {}
}
class B extends A
{
    private function m() {} // refused here
}
echo "after\n";
