<?php
echo "before\n";
interface I
{
    static function m();
}
class C implements I
{
    static function m() { return "c"; }
}
echo C::m(), "\n";
echo "after\n";
