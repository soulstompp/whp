<?php
echo "before\n";
interface I
{
    static function m();
}
class C implements I
{
    static function m() {}
}
echo "after\n";
