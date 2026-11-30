<?php
echo "before\n";
class A
{
    public static function m() {}
}
class B extends A
{
    protected function m() {}
}
echo "after\n";
