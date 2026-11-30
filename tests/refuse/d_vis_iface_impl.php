<?php
echo "before\n";
interface I
{
    function m();
}
class C implements I
{
    protected function m() {} // refused here
}
echo "after\n";
