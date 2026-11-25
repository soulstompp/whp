<?php
echo "before\n";
interface I
{
    static function m();
}
class C implements I
{
    function m() {} // refused here
}
echo "after\n";
